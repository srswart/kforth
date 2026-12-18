// Shared by the interpreter and generated Rust. Locations are typed by the
// checker. A slot index is internal and never a host address.
#[derive(Clone, Default)]
pub struct Store {
    pub cells: Vec<i32>,
}
