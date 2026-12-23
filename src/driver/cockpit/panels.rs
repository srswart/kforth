//! Panel geometry is in terminal columns. Adjacent panes share a divider cell.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Pane {
    #[default]
    Words,
    Inspector,
    Console,
}

impl Pane {
    pub const ALL: [Self; 3] = [Self::Words, Self::Inspector, Self::Console];

    pub fn name(self) -> &'static str {
        match self {
            Self::Words => "Words",
            Self::Inspector => "Inspector",
            Self::Console => "Console",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Divider {
    Left,
    Right,
}

#[derive(Clone, Copy)]
pub(super) struct Column {
    pub pane: Pane,
    pub left: usize,
    pub right: usize, // inclusive, shared with the next pane
}

impl Column {
    pub fn inner(self) -> usize {
        self.right.saturating_sub(self.left + 1)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Panels {
    pub focus: Pane,
    pub offsets: [usize; 3],
    pub drag: Option<Divider>,
    // Percentages in thousandths retain a user's proportions across terminal resizes.
    left_share: usize,
    right_share: usize,
}

impl Default for Panels {
    fn default() -> Self {
        Self {
            focus: Pane::Words,
            offsets: [0; 3],
            drag: None,
            left_share: 270,
            right_share: 280,
        }
    }
}

impl Panels {
    pub fn columns(&self, width: usize) -> Vec<Column> {
        use Pane::*;
        let end = width.saturating_sub(1);
        let side = |share| (end * share + 500usize) / 1000;
        match width {
            0..72 => vec![Column {
                pane: self.focus,
                left: 0,
                right: end,
            }],
            72..100 => {
                let split = side(self.left_share).clamp(16, end - 28);
                let body = if self.focus == Console {
                    Console
                } else {
                    Inspector
                };
                vec![
                    Column {
                        pane: Words,
                        left: 0,
                        right: split,
                    },
                    Column {
                        pane: body,
                        left: split,
                        right: end,
                    },
                ]
            }
            _ => {
                let right = end - side(self.right_share).clamp(18, end - 44);
                let left = side(self.left_share).clamp(16, right - 28);
                vec![
                    Column {
                        pane: Words,
                        left: 0,
                        right: left,
                    },
                    Column {
                        pane: Inspector,
                        left,
                        right,
                    },
                    Column {
                        pane: Console,
                        left: right,
                        right: end,
                    },
                ]
            }
        }
    }

    pub fn resize(&mut self, width: usize, divider: Divider, x: usize) {
        let cols = self.columns(width);
        if cols.len() < 2 {
            return;
        }
        let end = width - 1;
        let share = |n| (n * 1000 + end / 2) / end;
        match divider {
            Divider::Left => self.left_share = share(x.clamp(16, cols[1].right - 28)),
            Divider::Right if cols.len() == 3 => {
                self.left_share = share(cols[0].right);
                self.right_share = share(end - x.clamp(cols[0].right + 28, end - 18));
            }
            Divider::Right => {}
        }
    }

    pub fn nudge(&mut self, width: usize, delta: isize) {
        let cols = self.columns(width);
        if cols.len() < 2 {
            return;
        }
        let (divider, edge) = if cols.len() == 3 && self.focus == Pane::Console {
            (Divider::Right, cols[1].right)
        } else {
            (Divider::Left, cols[0].right)
        };
        self.resize(width, divider, edge.saturating_add_signed(delta));
    }

    pub fn scroll(&mut self, pane: Pane, delta: isize) {
        let offset = &mut self.offsets[pane as usize];
        *offset = offset.saturating_add_signed(delta);
    }
}

// Row 0 is the project header, row 1 the upper border. Three footer rows carry
// feedback, input and status. Row height - 4 is the lower border.
pub(super) fn page_rows(height: usize) -> usize {
    height.saturating_sub(6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamped_splits_remain_usable_across_breakpoints() {
        let mut panels = Panels::default();
        for width in [100, 180, 72, 99, 46, 120] {
            for edge in [0, width, usize::MAX] {
                panels.resize(width, Divider::Left, edge);
                panels.resize(width, Divider::Right, edge);
                let cols = panels.columns(width);
                assert_eq!(cols[0].left, 0);
                assert_eq!(cols.last().unwrap().right, width - 1);
                assert!(cols.iter().all(|c| c.inner() >= 15));
                assert!(cols.windows(2).all(|p| p[0].right == p[1].left));
                if width >= 72 {
                    assert!(cols[1].inner() >= 27);
                }
            }
        }
    }

    #[test]
    fn compact_views_preserve_scroll_and_wide_split_proportions() {
        let mut panels = Panels::default();
        panels.resize(121, Divider::Left, 36);
        panels.focus = Pane::Console;
        panels.nudge(121, 3);
        let right = panels.columns(121)[1].right;
        panels.scroll(Pane::Inspector, 11);
        panels.scroll(Pane::Console, 7);
        assert_eq!(panels.columns(46)[0].pane, Pane::Console);
        assert_eq!(panels.columns(80)[1].pane, Pane::Console);
        assert_eq!(panels.columns(241)[0].right, 72);
        assert_eq!(panels.columns(121)[1].right, right);
        assert_eq!(panels.offsets, [0, 11, 7]);
    }
}
