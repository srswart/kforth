const paths = {
  image: "M4 3h16a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1ZM3 17l5-5 4 4 4-5 5 6M15 7a1 1 0 1 1-2 0 1 1 0 0 1 2 0",
  book: "M12 6C9 4 5 4 2 5v14c3-1 7-1 10 1 3-2 7-2 10-1V5c-3-1-7-1-10 1v14",
  reset: "M3 4v6h6M3 10a9 9 0 1 1 2 8",
  code: "m6.5 7-5 5 5 5M17.5 7l5 5-5 5M14.5 3l-5 18",
  down: "m6 9 6 6 6-6",
  cube: "m12 2 9 5v10l-9 5-9-5V7zM3 7l9 5 9-5m-9 5v10",
  play: "M6 4v16l14-8Z",
  file: "M14 2H5v20h14V7l-5-5v6h5M9 12h6m-6 4h4",
  folder: "M2 18V5h7l2 2h9v4M2 19l3-8h17l-3 8z",
  download: "M12 3v12m-5-5 5 5 5-5M3 15v5h18v-5",
  terminal: "m4 5 7 7-7 7m9 0h8",
  erase: "M4 17q-1-1 0-2L15 4q1-1 2 0l4 4q1 1 0 2L11 20H7ZM9 10l6 6m-5 4h11",
  enter: "M20 5v10H4m5-5-5 5 5 5",
  layers: "m2 7 10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5",
  trash: "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15m-8 4v7m4-7v7",
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0zm-2 5 6 6",
  close: "M6 6l12 12M18 6 6 18",
};

for (const icon of document.querySelectorAll("[data-icon]")) {
  icon.innerHTML = `<svg aria-hidden="true" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.8"
    stroke-linecap="round" stroke-linejoin="round" fill="none"><path d="${paths[icon.dataset.icon]}"/></svg>`;
}
