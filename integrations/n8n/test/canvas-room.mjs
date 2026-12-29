// SPDX-License-Identifier: MIT
// What covers something else on the canvas of an open n8n editor. A template is drawn again by every
// version of n8n, with its own fonts and lines, so the page itself is measured: the text of the notes,
// the nodes, the names under them and the lines between them.
//
// Pass the page, or the frame, that holds the canvas. The answer is a list of sentences, empty when
// every note, node and name has its own room.

/** Everything on the canvas that covers something else, in words. */
export const covered = (view) => view.evaluate(() => {
	const box = (rect) => ({ left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom });
	const scale = new DOMMatrix(getComputedStyle(document.querySelector('.vue-flow__transformationpane')).transform).a;
	const slack = scale; // one unit of the canvas
	const meets = (a, b, by = slack) => a.left + by < b.right && b.left + by < a.right && a.top + by < b.bottom && b.top + by < a.bottom;
	const holds = (out, inner) => out.left - slack <= inner.left && out.top - slack <= inner.top && out.right + slack >= inner.right && out.bottom + slack >= inner.bottom;
	// The lines of text alone: the box of a name is wider than its words.
	const lines = (element) => {
		const [found, walker] = [[], document.createTreeWalker(element, NodeFilter.SHOW_TEXT)];
		while (walker.nextNode()) {
			const range = document.createRange();
			range.selectNodeContents(walker.currentNode);
			found.push(...[...range.getClientRects()].filter((rect) => rect.width > 1 && rect.height > 1).map(box));
		}
		return found;
	};
	const notes = [], nodes = [];
	for (const element of document.querySelectorAll('.vue-flow__node')) {
		const note = element.querySelector('[data-test-id="sticky"]');
		if (note) {
			const text = note.querySelector('[class*="_wrapper_"] > div') ?? note;
			notes.push({ name: `the note "${text.textContent.trim().split('\n')[0].slice(0, 40)}"`, box: box(note.getBoundingClientRect()), text: lines(text) });
		} else {
			const label = element.querySelector('[class*="_description_"]');
			nodes.push({ name: `"${(label?.firstElementChild ?? element).textContent.trim()}"`, box: box(element.getBoundingClientRect()), text: label ? lines(label) : [] });
		}
	}
	const edges = [...document.querySelectorAll('.vue-flow__edge-path')].map((path) => {
		const [matrix, length] = [path.getScreenCTM(), path.getTotalLength()];
		return Array.from({ length: Math.ceil(length / 4) + 1 }, (_, step) => {
			const { x, y } = path.getPointAtLength(Math.min(length, step * 4)).matrixTransform(matrix);
			return { left: x, right: x, top: y, bottom: y };
		});
	});
	const found = new Set();
	// A warning stands in a section, around the node it speaks of, away from the text of the section.
	const warns = (small, large) => holds(large.box, small.box) && !large.text.some((line) => meets(line, small.box)) && nodes.filter((node) => meets(small.box, node.box)).length === 1;
	// A version of n8n that names its parts otherwise must not pass for a tidy canvas.
	if (!notes.length || !nodes.length || !edges.length || [...notes, ...nodes].some((part) => !part.text.length)) found.add('a note, a node, a name or a line was not found: the canvas is not measured');
	notes.forEach((note, index) => {
		if (!note.text.every((line) => holds(note.box, line))) found.add(`${note.name} does not show all its text`);
		for (const other of notes.slice(index + 1)) if (meets(note.box, other.box) && !warns(note, other) && !warns(other, note)) found.add(`${note.name} covers ${other.name}`);
		for (const line of note.text) {
			for (const node of nodes) if ([node.box, ...node.text].some((part) => meets(line, part))) found.add(`${node.name} covers the text of ${note.name}`);
			if (edges.some((edge) => edge.some((point) => meets(line, point, 0)))) found.add(`a line crosses the text of ${note.name}`);
		}
		for (const node of nodes) {
			const parts = [node.box, ...node.text];
			if (parts.some((part) => meets(note.box, part)) && !parts.every((part) => holds(note.box, part))) found.add(`${node.name} stands across the edge of ${note.name}`);
		}
	});
	nodes.forEach((node, index) => {
		for (const other of nodes.slice(index + 1)) if ([node.box, ...node.text].some((part) => [other.box, ...other.text].some((far) => meets(part, far)))) found.add(`${node.name} covers ${other.name}`);
		if (edges.some((edge) => edge.some((point) => node.text.some((line) => meets(line, point, 0))))) found.add(`a line crosses the name ${node.name}`);
		if (edges.some((edge) => edge.some((point) => meets(node.box, point, 8 * scale)))) found.add(`a line crosses the node ${node.name}`);
	});
	return [...found];
});

/** The pairs of lines that cross each other, in words. Two lines that leave or reach the same step may meet beside it. */
export const crossed = (view) => view.evaluate(() => {
	const scale = new DOMMatrix(getComputedStyle(document.querySelector('.vue-flow__transformationpane')).transform).a;
	const lines = [...document.querySelectorAll('.vue-flow__edge')].map((edge) => {
		const path = edge.querySelector('.vue-flow__edge-path');
		const [matrix, length] = [path.getScreenCTM(), path.getTotalLength()];
		const points = Array.from({ length: Math.ceil(length / 6) + 1 }, (_, step) => {
			const { x, y } = path.getPointAtLength(Math.min(length, step * 6)).matrixTransform(matrix);
			return [x, y];
		});
		return { points, name: edge.getAttribute('data-id') ?? edge.id ?? '' };
	});
	const side = ([ax, ay], [bx, by], [cx, cy]) => Math.sign((bx - ax) * (cy - ay) - (by - ay) * (cx - ax));
	const near = ([ax, ay], [bx, by]) => Math.hypot(ax - bx, ay - by) < 24 * scale;
	const found = new Set();
	lines.forEach((one, index) => {
		for (const two of lines.slice(index + 1)) {
			const ends = [one.points[0], one.points.at(-1)].filter((end) => near(end, two.points[0]) || near(end, two.points.at(-1)));
			for (let i = 1; i < one.points.length; i++) for (let j = 1; j < two.points.length; j++) {
				const [a, b, c, d] = [one.points[i - 1], one.points[i], two.points[j - 1], two.points[j]];
				if (Math.max(a[0], b[0]) < Math.min(c[0], d[0]) || Math.max(c[0], d[0]) < Math.min(a[0], b[0])) continue;
				if (side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0 && !ends.some((end) => near(end, a))) found.add(`the lines ${one.name} and ${two.name} cross`);
			}
		}
	});
	return lines.length > 1 ? [...found] : ['no line was found'];
});
