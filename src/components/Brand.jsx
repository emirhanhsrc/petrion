/** "HUAWEI FreeBuds 6i" as a heading: maker dropped, the "i" of "6i" kept small. */
export default function Brand({ name }) {
  const model = (name ?? 'Perion').replace(/^(HUAWEI|HONOR)\s+/i, '');
  // Headings are upper-cased by CSS, which would follow the interface language.
  return <span className="brand" lang="en">{model.toUpperCase().replace(/(\d)I\b/g, '$1i')}</span>;
}
