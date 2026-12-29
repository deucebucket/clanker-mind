const Circuit = (() => {
  const ORDER = [
    "answers", "holds", "steers", "fit", "taught", "called", "worn", "recites",
    "attuned", "keeps", "agrees", "repeats", "length", "more"
  ];
  const GROUPS = {
    source_core: ["answers", "holds", "steers", "fit"],
    source_history: ["taught", "called", "worn", "recites"],
    source_alignment: ["attuned", "keeps", "agrees", "repeats"],
    source_shape: ["length", "more"]
  };
  const TITLES = {
    answers: "Answer fit", holds: "Weakest word link", steers: "Listener effect",
    fit: "Word sequence", taught: "Past lessons", called: "Lessons for these cues",
    worn: "Overuse", recites: "Recitation", attuned: "Emotional fit",
    keeps: "Topic match", agrees: "Draft agreement", repeats: "Recent repeat",
    length: "Length", more: "Extra sentences"
  };
  const catalog = Object.freeze({
    source_core: Object.freeze({title:"Answer and response",description:"Answer fit, word links, listener effect, and sequence.",kind:"source"}),
    source_history: Object.freeze({title:"Learning history",description:"Lessons, cue-specific lessons, overuse, and recitation.",kind:"source"}),
    source_alignment: Object.freeze({title:"Tone and topic",description:"Emotional fit, topic match, agreement, and repetition.",kind:"source"}),
    source_shape: Object.freeze({title:"Reply shape",description:"Length and extra sentences.",kind:"source"}),
    ...Object.fromEntries(ORDER.map(term => [
      "term_" + term,
      Object.freeze({title:TITLES[term],description:"One measured contribution from the draft.",kind:"source"})
    ])),
    mix: Object.freeze({title:"Mix",description:"Add connected input vectors in wire order.",kind:"mix"}),
    winner: Object.freeze({title:"Winner",description:"Choose the highest score; the last equal score wins.",kind:"winner"})
  });

  const MAX_NODES = 64, MAX_EDGES = 256, MAX_COORD = 4096, MAX_WEIGHT = 100;
  const plain = value => value !== null && typeof value === "object" &&
    (Object.getPrototypeOf(value) === Object.prototype || Object.getPrototypeOf(value) === null);
  const err = message => { throw new Error(message); };

  function cloneNode(node) {
    return {id:node.id, type:node.type, x:node.x, y:node.y, weight:node.weight};
  }

  function validate(graph) {
    if (!plain(graph) || Object.keys(graph).some(key => key !== "nodes" && key !== "edges")) err("invalid graph object");
    if (!Array.isArray(graph.nodes) || !Array.isArray(graph.edges)) err("graph needs node and edge lists");
    if (graph.nodes.length > MAX_NODES || graph.edges.length > MAX_EDGES) err("graph is too large");
    const nodes = [], ids = new Set();
    let winners = 0;
    for (const node of graph.nodes) {
      if (!plain(node)) err("invalid node");
      const allowed = ["id", "type", "x", "y", "weight"];
      if (Object.keys(node).some(key => !allowed.includes(key))) err("unknown node option");
      if (typeof node.id !== "string" || !/^n[1-9][0-9]{0,3}$/.test(node.id) || ids.has(node.id)) err("invalid or duplicate node id");
      if (typeof node.type !== "string" || !Object.prototype.hasOwnProperty.call(catalog, node.type)) err("unknown node type");
      if (!Number.isInteger(node.x) || node.x < 0 || node.x > MAX_COORD ||
          !Number.isInteger(node.y) || node.y < 0 || node.y > MAX_COORD) err("invalid node position");
      if (typeof node.weight !== "number" || !Number.isFinite(node.weight) ||
          Math.abs(node.weight) > MAX_WEIGHT) err("invalid node weight");
      if (catalog[node.type].kind === "winner") winners++;
      ids.add(node.id);
      nodes.push(cloneNode(node));
    }
    if (winners > 1) err("only one winner is allowed");

    const byId = new Map(nodes.map(node => [node.id, node]));
    const edges = [], wires = new Set(), incoming = new Map(), outgoing = new Map();
    for (const edge of graph.edges) {
      if (!plain(edge) || Object.keys(edge).some(key => key !== "from" && key !== "to")) err("invalid edge");
      if (typeof edge.from !== "string" || typeof edge.to !== "string" || !byId.has(edge.from) || !byId.has(edge.to)) err("edge points to an unknown node");
      if (edge.from === edge.to) err("self wires are not allowed");
      const wire = edge.from + "\u0000" + edge.to;
      if (wires.has(wire)) err("duplicate wire");
      wires.add(wire);
      const from = byId.get(edge.from), to = byId.get(edge.to);
      if (catalog[from.type].kind === "winner") err("winner cannot feed another node");
      if (catalog[to.type].kind === "source") err("source nodes take no inputs");
      edges.push({from:edge.from, to:edge.to});
      incoming.set(edge.to, (incoming.get(edge.to) || 0) + 1);
      outgoing.set(edge.from, (outgoing.get(edge.from) || 0) + 1);
    }

    // Kahn's algorithm rejects every directed cycle without changing wire order.
    const degree = new Map(nodes.map(node => [node.id, incoming.get(node.id) || 0]));
    const ready = nodes.filter(node => degree.get(node.id) === 0).map(node => node.id);
    let seen = 0;
    while (ready.length) {
      const id = ready.pop(); seen++;
      for (const edge of edges) if (edge.from === id) {
        const next = degree.get(edge.to) - 1;
        degree.set(edge.to, next);
        if (next === 0) ready.push(edge.to);
      }
    }
    if (seen !== nodes.length) err("cycles are not allowed");
    return {nodes, edges};
  }

  function initial() {
    const nodes = [
      {id:"n1", type:"source_core", x:24, y:24, weight:1},
      {id:"n2", type:"source_history", x:24, y:142, weight:1},
      {id:"n3", type:"source_alignment", x:24, y:260, weight:1},
      {id:"n4", type:"source_shape", x:24, y:378, weight:1},
      {id:"n5", type:"mix", x:302, y:201, weight:1},
      {id:"n6", type:"winner", x:570, y:201, weight:1}
    ];
    const edges = ["n1", "n2", "n3", "n4"].map(from => ({from, to:"n5"}));
    edges.push({from:"n5", to:"n6"});
    return {nodes, edges};
  }

  function connect(graph, from, to) {
    const safe = validate(graph);
    if (typeof from !== "string" || typeof to !== "string") err("wire endpoints must be node ids");
    return validate({nodes:safe.nodes, edges:[...safe.edges, {from, to}]});
  }

  function contribution(draft, term) {
    const value = draft && draft.contributions && draft.contributions[term];
    if (typeof value !== "number" || !Number.isFinite(value)) err("draft is missing a finite contribution: " + term);
    return value;
  }

  function evaluate(graph, drafts) {
    const safe = validate(graph);
    if (!Array.isArray(drafts) || drafts.length === 0) err("at least one draft is required");
    if (drafts.length > 512) err("too many drafts");
    if (safe.nodes.filter(node => catalog[node.type].kind === "winner").length !== 1) err("graph needs one winner");
    const byId = new Map(safe.nodes.map(node => [node.id, node]));
    const winner = safe.nodes.find(node => catalog[node.type].kind === "winner");
    const inputs = new Map(safe.nodes.map(node => [node.id, []]));
    for (const edge of safe.edges) inputs.get(edge.to).push(byId.get(edge.from));
    if (!(inputs.get(winner.id) || []).length) err("winner needs an input");
    const reachesWinner = start => {
      const visited = new Set(), todo = [start];
      while (todo.length) {
        const current = todo.pop();
        if (current === winner.id) return true;
        if (visited.has(current)) continue;
        visited.add(current);
        for (const edge of safe.edges) if (edge.from === current) todo.push(edge.to);
      }
      return false;
    };
    for (const node of safe.nodes) {
      if (!reachesWinner(node.id)) err("module does not reach the winner");
    }
    const values = {};
    const partsById = {};
    const sumParts = parts => drafts.map((_, index) => {
      let total = 0;
      for (const part of parts) total += part.values[index];
      return total;
    });
    const pending = new Set(safe.nodes.map(node => node.id));
    while (pending.size) {
      let progressed = false;
      for (const id of [...pending]) {
        const node = byId.get(id), kind = catalog[node.type].kind;
        const parents = inputs.get(id) || [];
        if (kind === "source") {
          if (parents.length) err("source nodes cannot have inputs");
          const terms = GROUPS[node.type] || [node.type.slice(5)];
          const parts = terms.map(term => ({
            term,
            values:drafts.map(draft => contribution(draft, term) * node.weight)
          }));
          partsById[id] = parts;
          values[id] = sumParts(parts);
          if (values[id].some(value => !Number.isFinite(value))) err("score overflow");
          pending.delete(id); progressed = true; continue;
        }
        if (!parents.length) continue;
        if (parents.some(parent => !Object.prototype.hasOwnProperty.call(values, parent.id))) continue;
        const parts = parents.flatMap(parent => (partsById[parent.id] || []).map(part => ({
          term:part.term, values:part.values.map(value => value * node.weight)
        })));
        if (!parts.length) continue;
        const vector = sumParts(parts);
        if (vector.some(value => !Number.isFinite(value))) err("score overflow");
        // Collapse a mixed result before fan-out. A branching DAG can have
        // exponentially many paths even with a modest number of wires.
        partsById[id] = [{term:id,values:vector}];
        values[id] = vector;
        pending.delete(id); progressed = true;
      }
      if (!progressed) err("graph has incomplete connections");
    }
    const scores = values[winner.id];
    if (!Array.isArray(scores) || scores.length !== drafts.length) err("winner has no score vector");
    let index = 0;
    for (let i = 1; i < scores.length; i++) if (scores[i] >= scores[index]) index = i;
    return {index, scores:scores.slice(), values};
  }

  return {catalog, initial, validate, connect, evaluate};
})();
