const paths = {
  newChat: "M8.5 3H3v10h10V7.5M6.5 9.5l.4-2 5.4-5.4 1.6 1.6-5.4 5.4z",
  book: "M2 3h4.5L8 4.2 9.5 3H14v9.5H9.5L8 13.7l-1.5-1.2H2zM8 4.2v9.5",
  graph:
    "M6 4a2 2 0 1 1-4 0 2 2 0 0 1 4 0M14 6.5a2 2 0 1 1-4 0 2 2 0 0 1 4 0M8.5 12a2 2 0 1 1-4 0 2 2 0 0 1 4 0M5.9 4.6l4.2 1.3M4.6 5.9l1.3 4.2M10.7 8l-2.8 2.7",
  settings:
    "M10 8a2 2 0 1 1-4 0 2 2 0 0 1 4 0M12.5 8a4.5 4.5 0 1 1-9 0 4.5 4.5 0 0 1 9 0M8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2M3.4 3.4l1.4 1.4M11.2 11.2l1.4 1.4M3.4 12.6l1.4-1.4M11.2 4.8l1.4-1.4",
  import: "M8 2v8M4.5 6.5 8 10l3.5-3.5M2.5 10v3.5h11V10",
  chat: "M2 3h12v8.5H7L4 14v-2.5H2z",
  note: "M4 2h5.5L12 4.5V14H4zM6 7h4M6 9.5h4",
  file: "M11.5 6.5 7 11a1.8 1.8 0 0 1-2.6-2.6l5-5a2.9 2.9 0 0 1 4.1 4.1l-5.4 5.4",
  chevron: "M6 4l4 4-4 4",
  plus: "M8 3v10M3 8h10",
  minus: "M3 8h10",
  square: "M4 4h8v8H4z",
  cross: "M4 4l8 8M12 4l-8 8",
  fit: "M3 6V3h3M10 3h3v3M13 10v3h-3M6 13H3v-3",
  send: "M8 13V3.5M4 7.5l4-4 4 4",
};

export type IconName = keyof typeof paths;

export function Icon({ name }: { name: IconName }) {
  return (
    <svg className="icon" viewBox="0 0 16 16" aria-hidden="true">
      <path d={paths[name]} />
    </svg>
  );
}
