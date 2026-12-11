/** `label` broken into lines no wider than `width` where its words allow, as a browser wraps it; `wide` measures
 *  a piece of text. A single word wider than `width` keeps a line to itself. */
export function wrapLines(label: string, width: number, wide: (piece: string) => number): string[] {
  const lines: string[] = [];
  for (const word of label.trim().split(/\s+/).filter(Boolean)) {
    const tried = lines.length ? `${lines[lines.length - 1]} ${word}` : word;
    if (lines.length && wide(tried) <= width) lines[lines.length - 1] = tried;
    else lines.push(word);
  }
  return lines;
}
