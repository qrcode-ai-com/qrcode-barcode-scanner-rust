// SPDX-License-Identifier: MIT
// `vsce package` refuses SVG images from hosts outside its badge list, and the Ask AI badges are
// SVG files of this repository. The README packed in the VSIX keeps every link and sentence of
// the repository README; only those badge images become text links.
//
// VS Code 1.74 and later, the Marketplace and Open VSX play a <video> whose addresses are full https
// addresses, and GitHub removes the tag. So the repository README keeps the linked poster of the film
// (scripts/readme_films.py), and the packed README holds the player in its place. The file is a silent
// copy of the film, H.264 1280x720, in profile/assets/ of the organization's `.github` repository:
// this repository keeps no video, and raw.githubusercontent.com does not serve one as video/mp4.
// A new film gets a new file name, since jsDelivr keeps a file of a branch for days.
const FILM = /^\[!\[([^\]\n]+)\]\((https:\/\/[^)\s]+\/docs\/assets\/films\/)vscode\.jpg\?v=[0-9a-f]{12}\)\]\((https:\/\/www\.youtube\.com\/watch\?v=[\w-]{11})\)$/;
export const FILM_FILE = 'https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@main/profile/assets/film-vscode.mp4';
const BADGE = /^\[!\[([^\]\n]+)\]\((https:\/\/[^)\s]+\.svg)\)\]\((https:\/\/[^)\s]+)\)$/;

export function marketplaceReadme(text) {
  const out = [];
  let row = [];
  const flush = () => {
    if (row.length > 0) out.push(row.join(' · '));
    row = [];
  };
  // A Windows checkout may hold CRLF lines; the packed README uses LF on every platform.
  for (const line of text.replace(/\r\n/g, '\n').split('\n')) {
    const film = FILM.exec(line);
    if (film) {
      flush();
      const [, words, folder, address] = film;
      out.push('<p align="center">', `  <video controls muted playsinline preload="metadata" width="100%" title="${words}" poster="${folder}vscode-player.jpg" src="${FILM_FILE}"><a href="${address}">${words}</a></video>`, '</p>');
      continue;
    }
    const badge = BADGE.exec(line);
    if (badge) {
      row.push(`[Ask ${badge[1]}](${badge[3]})`);
    } else {
      flush();
      out.push(line);
    }
  }
  flush();
  const result = out.join('\n');
  const svg = /!\[[^\]]*\]\([^)]*\.svg[)?#]|<img[^>]+src="[^"]*\.svg["?#]/i.exec(result);
  if (svg) throw new Error(`The packed README still shows an SVG image: ${svg[0]}`);
  return result;
}
