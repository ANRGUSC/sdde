// Independent finite model; not a run of the contract or of Stateright-TL.
for (const ext of [false, true]) {
  const D = 5, P = 2, H = 2;
  const initial = {t: 0, b: 0, s: 0, z: 0, v: 0, rb: 0, rs: 0};
  const key = JSON.stringify, queue = [initial], seen = new Set([key(initial)]);
  let edges = 0, pending = 0, expired = 0;
  const phases = new Set();
  for (let i = 0; i < queue.length; ++i) {
    const q = queue[i], done = q.z !== 0;
    phases.add(q.z);
    if (q.b && q.s && !done) pending++;
    const next = [['idle', {}]];
    if (q.t < H) next.push(['tick', {t: q.t + 1}]);
    if (!done && (!ext || q.t < H)) {
      if (!q.b) next.push(['buyer', {b: 1, v: q.v + D}]);
      if (!q.s) next.push(['seller', {s: 1, v: q.v + D}]);
      if (q.b && q.s) next.push(['settle', {z: 1, v: 0, rb: D-P, rs: D+P}]);
    }
    if (ext && !done && q.t === H && (q.b || q.s)) {
      expired++;
      next.push(['refund', {z: 2, v: 0, rb: q.b*D, rs: q.s*D}]);
      if (!next.some(([a]) => a === 'refund') ||
          next.some(([a]) => !['idle','refund'].includes(a))) {
        throw Error('refund not persistently enabled');
      }
    }
    for (const [, patch] of next) {
      edges++;
      const n = {...q, ...patch};
      if (n.v+n.rb+n.rs !== D*(n.b+n.s) ||
          (done && n.z !== q.z) ||
          (n.z === 1 && (!n.b || !n.s || n.rb !== D-P || n.rs !== D+P)) ||
          (n.z === 2 && (n.rb !== D*n.b || n.rs !== D*n.s))) {
        throw Error('invariant violation');
      }
      const k = key(n);
      if (!seen.has(k)) { seen.add(k); queue.push(n); }
    }
  }
  console.log(JSON.stringify({deadlineVariant: ext, states: queue.length, edges, reachableBothPending: pending,
    phases: [...phases], expiredRefundEligibleStates: expired}));
}
