// Enhance the same linked text index that readers use without scripting.
(() => {
    const root = document.getElementById('ab-graph-home');
    if (!root || location.pathname.endsWith('/print.html')) return;

    const select = selector => root.querySelector(selector);
    const prefix = '#ab-graph-';
    const textPrefix = '#ab-graph-text-';
    const kinds = ['Anchor', 'Decision', 'Requirement'];
    const records = Array.from(root.querySelectorAll('.graph-entry'), entry => {
        const targets = selector => Array.from(entry.querySelectorAll(selector), a => a.hash.slice(textPrefix.length));
        return {
            id: entry.id.slice(prefix.length - 1),
            kind: entry.dataset.kind,
            title: entry.querySelector('h3 span').textContent,
            chapter: entry.querySelector('.graph-chapter').textContent,
            statement: entry.querySelector('.graph-statement').textContent,
            definition: entry.querySelector('.graph-definition').getAttribute('href'),
            cites: targets('.graph-cites a'),
            citedBy: targets('.graph-cited-by a'),
            criteria: entry.querySelector('.graph-criteria ul'),
        };
    });
    const byId = new Map(records.map(record => [record.id, record]));
    const edges = records.flatMap(record => record.cites.map(target => [record.id, target]));
    const search = select('#ab-graph-search');
    const viewport = select('.graph-map');
    let selected;
    let expanded = false;

    function html(tag, text, className) {
        const node = document.createElement(tag);
        if (text) node.textContent = text;
        if (className) node.className = className;
        return node;
    }

    function link(text, href, className) {
        const a = html('a', text, className);
        a.setAttribute('href', href);
        return a;
    }

    function recordLink(record) {
        return link(record.title, prefix + record.id);
    }

    function svg(tag, attrs, text) {
        const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
        for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, value);
        if (text) node.textContent = text;
        return node;
    }

    function pathsThroughDecisions(record) {
        if (record.kind === 'Decision') return [];
        const direction = record.kind === 'Anchor' ? 'cites' : 'citedBy';
        const decisions = record[direction].map(id => byId.get(id)).filter(r => r.kind === 'Decision');
        return decisions.flatMap(decision => decision[direction].map(id => [decision, byId.get(id)]));
    }

    function directory() {
        const query = search.value.trim().toLowerCase();
        const matches = records.filter(r => `${r.title} ${r.id}`.toLowerCase().includes(query));
        const results = select('.graph-results');
        results.replaceChildren();
        select('.graph-matches').textContent = `${matches.length} of ${records.length} records`;
        for (const record of matches) {
            const a = link('', prefix + record.id, 'graph-result');
            a.dataset.kind = record.kind;
            if (record === selected) a.setAttribute('aria-current', 'true');
            a.append(html('strong', record.title), html('code', record.id), html('small', record.chapter));
            const item = html('li');
            item.append(a);
            results.append(item);
        }
        if (!matches.length) results.append(html('li', 'No matching records. Clear the search to see all records.'));
        const ids = new Set(matches.map(r => r.id));
        for (const mark of viewport.querySelectorAll('.graph-point')) {
            mark.classList.toggle('dim', !ids.has(mark.dataset.id));
        }
    }

    function heading(paths) {
        const head = select('.graph-heading');
        head.replaceChildren();
        if (!selected) {
            head.append(html('h2', 'Whole Book'), html('p', 'Each arrow points to the authority a record cites. Select a mark to follow its citations.'));
            return;
        }
        const row = html('div', '', 'graph-heading-row');
        const kind = html('span', selected.kind, 'graph-kind');
        kind.dataset.kind = selected.kind;
        row.append(kind, link('← Whole Book', '#ab-graph-home'));
        const meta = html('p', '', 'graph-meta');
        meta.append(html('code', selected.id), ' · ', selected.chapter);
        const actions = html('div', '', 'graph-actions');
        actions.append(link('Open in chapter', selected.definition));
        if (paths.length) {
            const trace = html('button', 'Trace through decisions');
            trace.type = 'button';
            trace.setAttribute('aria-pressed', String(expanded));
            trace.addEventListener('click', () => {
                expanded = !expanded;
                history.replaceState({...history.state, abGraphExpanded: expanded}, '');
                render();
                select('.graph-actions button').focus({preventScroll: true});
            });
            actions.append(trace);
        }
        head.append(row, html('h2', selected.title), meta, html('p', selected.statement), actions);
    }

    function relationList(title, ids, empty) {
        const group = html('section');
        group.append(html('h3', `${title} (${ids.length})`));
        if (!ids.length) {
            group.append(html('p', empty));
            return group;
        }
        const list = html('ul');
        for (const id of ids) {
            const item = html('li');
            item.append(recordLink(byId.get(id)), html('small', id));
            list.append(item);
        }
        group.append(list);
        return group;
    }

    function relations(paths) {
        const panel = select('.graph-relations');
        panel.replaceChildren();
        panel.hidden = !selected;
        if (!selected) return;
        panel.append(
            relationList('Cites', selected.cites, 'This record cites no authority.'),
            relationList('Cited by', selected.citedBy, 'No record cites this one.'),
        );
        if (selected.criteria) {
            const group = html('section', '', 'graph-criteria');
            group.append(html('h3', 'Verification criteria'), selected.criteria.cloneNode(true));
            panel.append(group);
        }
        if (!expanded || !paths.length) return;
        const section = html('section', '', 'graph-paths');
        section.append(html('h3', selected.kind === 'Anchor' ? 'Requirements via decisions' : 'Anchors via decisions'));
        const list = html('ul');
        for (const [decision, end] of paths) {
            const item = html('li');
            item.append(recordLink(end), ' via ', recordLink(decision));
            list.append(item);
        }
        section.append(list);
        panel.append(section);
    }

    function titleLines(title) {
        const lines = [''];
        // Long identifiers also have to fit inside a focused node.
        for (const word of title.match(/\S{1,22}/gu) || []) {
            const last = lines.length - 1;
            if (lines[last] && lines[last].length + word.length >= 22) lines.push(word);
            else lines[last] += (lines[last] ? ' ' : '') + word;
        }
        return lines;
    }

    function glyph(kind, x, y, r) {
        const mark = {class: 'graph-glyph'};
        if (kind === 'Anchor') return svg('circle', {...mark, cx: x, cy: y, r});
        if (kind === 'Requirement') return svg('rect', {...mark, x: x - r, y: y - r, width: 2 * r, height: 2 * r, rx: 1});
        return svg('path', {...mark, d: `M${x} ${y-r-1} l${r+1} ${r+1} l-${r+1} ${r+1} l-${r+1} -${r+1} Z`});
    }

    function draw(paths) {
        let pairs = edges;
        let members = records;
        if (selected) {
            pairs = edges.filter(([from, to]) => from === selected.id || to === selected.id);
            if (expanded) {
                for (const [decision, end] of paths) {
                    pairs.push(selected.kind === 'Anchor' ? [decision.id, end.id] : [end.id, decision.id]);
                }
            }
            members = Array.from(new Set([selected.id, ...pairs.flat()]), id => byId.get(id));
        }
        const lanes = kinds.map(kind => members.filter(r => r.kind === kind).sort((a, b) => a.chapter.localeCompare(b.chapter) || a.id.localeCompare(b.id)));
        // Keep anchors grouped by chapter and place authorities near their referrers.
        if (!selected) {
            const ranks = new Map();
            const rank = record => {
                const known = record.citedBy.filter(id => ranks.has(id));
                return known.length ? known.reduce((sum, id) => sum + ranks.get(id), 0) / known.length : 1;
            };
            for (const lane of lanes) {
                lane.sort((a, b) => rank(a) - rank(b));
                lane.forEach((r, i) => ranks.set(r.id, (i + .5) / lane.length));
            }
        }
        const maxRows = Math.max(...lanes.map(lane => lane.length));
        const cardHeight = selected ? members.reduce((h, r) => Math.max(h, 24 + 13 * titleLines(r.title).length), 37) : 0;
        const height = selected ? Math.max(210, 65 + maxRows * (cardHeight + 16)) : Math.max(320, maxRows * 11 + 60);
        const columns = selected ? [12, 269, 526] : [93, 356, 618];
        const canvas = svg('svg', {viewBox: `0 0 714 ${height}`, role: 'group', 'aria-label': selected ? `Citations around ${selected.title}` : 'Whole Book citation map'});
        canvas.classList.toggle('focused', Boolean(selected));
        const defs = svg('defs', {});
        const arrow = svg('marker', {id: 'ab-graph-arrow', viewBox: '0 0 8 8', refX: 7, refY: 4, markerWidth: 5, markerHeight: 5, orient: 'auto'});
        arrow.append(svg('path', {d: 'M0 0 L8 4 L0 8 Z', class: 'graph-arrow'}));
        defs.append(arrow);
        canvas.append(defs);
        const positions = new Map();
        lanes.forEach((lane, col) => {
            const x = columns[col];
            if (!selected) canvas.append(svg('line', {x1: x, y1: 27, x2: x, y2: height-12, class: 'graph-guide'}));
            canvas.append(svg('text', {x: selected ? x + 86 : x, y: 18, 'text-anchor': 'middle', class: 'graph-lane'}, `${kinds[col]}s · ${lane.length}`));
            const top = 34 + cardHeight / 2;
            const bottom = height - 26 - cardHeight / 2;
            lane.forEach((r, i) => {
                const y = lane.length === 1 ? (top + bottom) / 2 : top + i * (bottom - top) / (lane.length - 1);
                positions.set(r.id, {x, y});
            });
        });
        const wires = [];
        for (const [from, to] of pairs) {
            const a = positions.get(from), b = positions.get(to);
            const start = a.x + (selected ? 174 : 5), end = b.x - (selected ? 3 : 6);
            const middle = (start + end) / 2;
            let d = `M${start} ${a.y} C${middle} ${a.y} ${middle} ${b.y} ${end} ${b.y}`;
            if (selected && byId.get(from).kind === 'Anchor' && byId.get(to).kind === 'Requirement') {
                const bottom = height - 12;
                d = `M${start} ${a.y} C${start+26} ${a.y} ${start+22} ${bottom} ${start+40} ${bottom} H${end-40} C${end-22} ${bottom} ${end-26} ${b.y} ${end} ${b.y}`;
            }
            const wire = svg('path', {d, class: 'graph-wire', 'marker-end': 'url(#ab-graph-arrow)', 'data-from': from, 'data-to': to});
            wires.push(wire);
            canvas.append(wire);
        }
        const note = select('.graph-caption');
        const caption = selected ? `${members.length} records · ${pairs.length} citations` : 'Hover or focus a mark to see its incoming and outgoing citations.';
        note.textContent = caption;
        for (const record of members) {
            const {x, y} = positions.get(record.id);
            const point = svg('a', {href: prefix + record.id, class: 'graph-point', 'data-kind': record.kind, 'data-id': record.id, 'aria-label': `${record.kind}: ${record.title}`});
            point.append(svg('title', {}, `${record.title} · ${record.id}`));
            if (selected) {
                const top = y - cardHeight / 2;
                if (record === selected) point.setAttribute('aria-current', 'true');
                point.append(svg('rect', {class: 'graph-node', x, y: top, width: 174, height: cardHeight, rx: 6}), glyph(record.kind, x + 11, top + 11, 3));
                point.append(svg('text', {class: 'graph-node-kind', x: x+20, y: top+14}, record.kind));
                titleLines(record.title).forEach((line, i) => point.append(svg('text', {class: 'graph-node-title', x: x+7, y: top+30+i*13}, line)));
            } else {
                point.append(svg('rect', {x: x-13, y: y-5, width: 26, height: 10, fill: 'transparent'}), glyph(record.kind, x, y, 3.8));
            }
            function highlight(active) {
                for (const wire of wires) {
                    const incident = wire.dataset.from === record.id || wire.dataset.to === record.id;
                    wire.classList.toggle('highlighted', active && incident);
                    wire.classList.toggle('dim', active && !incident);
                }
                note.textContent = active ? `${record.kind} · ${record.title} · ${record.cites.length} outgoing, ${record.citedBy.length} incoming` : caption;
            }
            point.addEventListener('mouseenter', () => highlight(true));
            point.addEventListener('mouseleave', () => highlight(false));
            point.addEventListener('focus', () => highlight(true));
            point.addEventListener('blur', () => highlight(false));
            canvas.append(point);
        }
        viewport.replaceChildren(canvas);
        const focus = canvas.querySelector('[aria-current]')?.getBoundingClientRect();
        if (focus) {
            const frame = viewport.getBoundingClientRect();
            viewport.scrollLeft += focus.left - frame.left + (focus.width - viewport.clientWidth) / 2;
            viewport.scrollTop += focus.top - frame.top + (focus.height - viewport.clientHeight) / 2;
        } else {
            viewport.scrollTo(0, 0);
        }
    }

    function render() {
        const paths = selected ? pathsThroughDecisions(selected) : [];
        heading(paths);
        relations(paths);
        draw(paths);
        directory();
    }

    function navigate(initial) {
        const hash = location.hash;
        const textMode = hash === '#ab-graph-index' || hash.startsWith(textPrefix);
        root.classList.toggle('text-mode', textMode);
        if (textMode) {
            // The native fragment target was hidden before switching views.
            const target = document.getElementById(hash.slice(1));
            if (target) {
                target.tabIndex = -1;
                if (!initial) target.focus({preventScroll: true});
                target.scrollIntoView();
            }
            return;
        }
        const id = hash !== '#ab-graph-home' && hash.startsWith(prefix) ? hash.slice(prefix.length) : '';
        selected = byId.get(id);
        expanded = Boolean(selected && history.state?.abGraphExpanded);
        const notice = select('.graph-notice');
        notice.hidden = !id || Boolean(selected);
        notice.textContent = notice.hidden ? '' : `The record ${id} is not in this Book. Search for another record.`;
        render();
        if (selected) {
            const title = select('.graph-heading h2');
            title.tabIndex = -1;
            if (!initial) title.focus({preventScroll: true});
            title.scrollIntoView({block: 'nearest'});
        }
    }

    search.addEventListener('input', directory);
    window.addEventListener('hashchange', () => navigate(false));
    root.classList.add('enhanced');
    navigate(true);
})();
