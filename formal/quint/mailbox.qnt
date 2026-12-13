// Kemloop phase 1: life cycle of a packet on the mailbox nodes
// (spec/05-mailbox-protocol.md, crates/mailbox-node).
//
// A packet is sent (its fragments are stored on the nodes that are up),
// held, then either collected (the nodes delete it and keep a tombstone) or
// expired (the nodes delete it at expires_at). Nodes go down and come back.
//
// Run:
//   quint test formal/quint/mailbox.qnt
//   quint run --max-samples=2000 --max-steps=40 --invariant=safety formal/quint/mailbox.qnt
module mailbox {
  // ---------------------------------------------------------------- params
  pure val NODES: Set[str] = Set("n1", "n2", "n3", "n4", "n5")
  pure val PACKETS: Set[str] = Set("p1", "p2")
  pure val HOUR = 3600
  pure val MAX_TTL = 72 * HOUR     // spec/05: retention at most 72 h
  pure val MAX_SKEW = 300          // created_at may be at most 300 s ahead

  pure def ceilDiv(a: int, b: int): int = (a + b - 1) / b
  pure def max(a: int, b: int): int = if (a > b) a else b

  // Code parameters for N reachable nodes (mailbox-node client::params_for).
  pure def paramsFor(N: int): { k: int, n: int } =
    if (N <= 1 or N >= 16) { k: 10, n: 16 }
    else {
      val m = ceilDiv(16, N)
      val f = max(1, (N - 1) / 2)
      { k: m * N - m * f, n: m * N }
    }

  // Fragments per node: the client caps each node at ceil(n / N).
  pure def capFor(N: int): int = ceilDiv(paramsFor(N).n, N)

  // Node failures the parameters are meant to survive.
  pure def failuresFor(N: int): int =
    if (N <= 1) 0
    else (paramsFor(N).n - paramsFor(N).k) / capFor(N)

  // ----------------------------------------------------------------- state
  type Meta = { sent: bool, created: int, expires: int, k: int, cap: int, f: int, collected: bool }

  var now: int
  var up: Set[str]
  var meta: str -> Meta
  // fragments of packet p held by node x
  var held: (str, str) -> int
  // node x keeps a tombstone for p (collected; refuse to store it again)
  var tomb: (str, str) -> bool
  // node x was up when packet p was sent
  var holder: (str, str) -> bool

  pure val NO_META: Meta = { sent: false, created: 0, expires: 0, k: 0, cap: 0, f: 0, collected: false }

  def liveFragments(p: str): int =
    NODES.filter(x => up.contains(x)).fold(0, (s, x) => s + held.get((x, p)))

  def holdersDown(p: str): int =
    NODES.filter(x => holder.get((x, p)) and not(up.contains(x))).size()

  // A node accepts fragments (spec/05 acceptance rules).
  def accepts(x: str, p: str, created: int, expires: int): bool = and {
    expires > now,
    expires - created <= MAX_TTL,
    expires > created,
    created <= now + MAX_SKEW,
    not(tomb.get((x, p))),
  }

  // --------------------------------------------------------------- actions
  action init = all {
    now' = 1_800_000_000,
    up' = NODES,
    meta' = PACKETS.mapBy(_ => NO_META),
    held' = tuples(NODES, PACKETS).mapBy(_ => 0),
    tomb' = tuples(NODES, PACKETS).mapBy(_ => false),
    holder' = tuples(NODES, PACKETS).mapBy(_ => false),
  }

  // The sender stores the packet on the nodes that are up, with the code
  // parameters for that many nodes.
  def canSend(p: str, ttl: int, skew: int): bool = and {
    not(meta.get(p).sent),
    up.size() >= 1,
    up.forall(x => accepts(x, p, now + skew, now + skew + ttl)),
  }

  action send(p: str, ttl: int, skew: int): bool = {
    val N = up.size()
    val created = now + skew
    val expires = created + ttl
    all {
      canSend(p, ttl, skew),
      meta' = meta.set(p, { sent: true, created: created, expires: expires,
                            k: paramsFor(N).k, cap: capFor(N), f: failuresFor(N), collected: false }),
      held' = NODES.fold(held, (h, x) => if (up.contains(x)) h.set((x, p), capFor(N)) else h),
      holder' = NODES.fold(holder, (h, x) => if (up.contains(x)) h.set((x, p), true) else h),
      now' = now, up' = up, tomb' = tomb,
    }
  }

  // The recipient rebuilds the packet from k fragments and sends the
  // collected attestation; the nodes that are up delete it and keep a
  // tombstone until expires_at.
  def canCollect(p: str): bool = and {
    meta.get(p).sent,
    not(meta.get(p).collected),
    now < meta.get(p).expires,
    liveFragments(p) >= meta.get(p).k,
  }

  action collect(p: str): bool = all {
    canCollect(p),
    meta' = meta.set(p, { ...meta.get(p), collected: true }),
    held' = NODES.fold(held, (h, x) => if (up.contains(x)) h.set((x, p), 0) else h),
    tomb' = NODES.fold(tomb, (t, x) => if (up.contains(x)) t.set((x, p), true) else t),
    now' = now, up' = up, holder' = holder,
  }

  // A node that missed the attestation (it was down) learns it later from
  // the chain or a peer and deletes too.
  action lateDelete(x: str, p: str): bool = all {
    up.contains(x),
    meta.get(p).collected,
    held.get((x, p)) > 0,
    held' = held.set((x, p), 0),
    tomb' = tomb.set((x, p), true),
    now' = now, up' = up, meta' = meta, holder' = holder,
  }

  // Someone tries to store a collected packet again: refused by tombstones.
  def canRestore(x: str, p: str): bool = and {
    up.contains(x),
    meta.get(p).collected,
    accepts(x, p, meta.get(p).created, meta.get(p).expires),
  }

  action restore(x: str, p: str): bool = all {
    canRestore(x, p),
    held' = held.set((x, p), meta.get(p).cap),
    now' = now, up' = up, meta' = meta, tomb' = tomb, holder' = holder,
  }

  action goDown(x: str): bool = all {
    up.contains(x),
    up' = up.exclude(Set(x)),
    now' = now, meta' = meta, held' = held, tomb' = tomb, holder' = holder,
  }

  action comeBack(x: str): bool = all {
    not(up.contains(x)),
    up' = up.union(Set(x)),
    now' = now, meta' = meta, held' = held, tomb' = tomb, holder' = holder,
  }

  // Time passes; every node deletes fragments and tombstones at expires_at
  // (the sweeper and the store's expiry index).
  action tick(dt: int): bool = {
    val t = now + dt
    all {
      now' = t,
      held' = held.keys().mapBy(xp => if (meta.get(xp._2).sent and meta.get(xp._2).expires <= t) 0 else held.get(xp)),
      tomb' = tomb.keys().mapBy(xp => if (meta.get(xp._2).sent and meta.get(xp._2).expires <= t) false else tomb.get(xp)),
      up' = up, meta' = meta, holder' = holder,
    }
  }

  action step = any {
    nondet p = PACKETS.oneOf()
    nondet x = NODES.oneOf()
    nondet ttl = Set(60, HOUR, MAX_TTL, MAX_TTL + 1).oneOf()
    nondet skew = Set(0, MAX_SKEW, MAX_SKEW + 1).oneOf()
    nondet dt = Set(1, 60, HOUR, 24 * HOUR).oneOf()
    any {
      send(p, ttl, skew),
      collect(p),
      lateDelete(x, p),
      restore(x, p),
      goDown(x),
      comeBack(x),
      tick(dt),
    }
  }

  // ------------------------------------------------------------ invariants

  // Nothing is held at or after its expiry time.
  val noDataAfterExpiry: bool =
    tuples(NODES, PACKETS).forall(xp =>
      held.get(xp) > 0 implies now < meta.get(xp._2).expires)

  // Retention never exceeds 72 h, and creation time was not too far ahead.
  val retentionBounded: bool =
    PACKETS.forall(p => meta.get(p).sent implies and {
      meta.get(p).expires - meta.get(p).created <= MAX_TTL,
      meta.get(p).expires > meta.get(p).created,
    })

  // A node that saw the collection holds no fragment of the packet.
  val tombstoneMeansDeleted: bool =
    tuples(NODES, PACKETS).forall(xp => tomb.get(xp) implies held.get(xp) == 0)

  // After collection, fragments remain only on nodes that were down at the
  // time and have not caught up yet; they go at expiry at the latest.
  val collectedOnlyOnLaggards: bool =
    tuples(NODES, PACKETS).forall(xp =>
      (meta.get(xp._2).collected and held.get(xp) > 0) implies not(tomb.get(xp)))

  // A packet that is not collected or expired can be rebuilt as long as no
  // more nodes holding it are down than its parameters allow.
  val availability: bool =
    PACKETS.forall(p => and {
        meta.get(p).sent, not(meta.get(p).collected), now < meta.get(p).expires,
        holdersDown(p) <= meta.get(p).f,
      } implies liveFragments(p) >= meta.get(p).k)

  val safety: bool = and {
    noDataAfterExpiry, retentionBounded, tombstoneMeansDeleted,
    collectedOnlyOnLaggards, availability,
  }

  // ------------------------------------------------------------------ tests

  // The code parameters survive the failures they promise, for 1 to 32 nodes.
  run paramsSurviveFailuresTest = {
    val ok = 1.to(32).forall(N => {
      val pr = paramsFor(N)
      val c = capFor(N)
      val used = if (N < pr.n) N else pr.n   // nodes that receive fragments
      and {
        pr.k >= 1, pr.k < pr.n,
        c * used >= pr.n,
        // after failuresFor(N) holders fail, at least k fragments remain
        (used - failuresFor(N)) * c >= pr.k,
      }
    })
    assert(ok)
  }

  // Five nodes: 12 of 20, four per node, two failures (the phase 1 gate).
  run fiveNodesTest = all {
    assert(paramsFor(5) == { k: 12, n: 20 }),
    assert(capFor(5) == 4),
    assert(failuresFor(5) == 2),
  }

  // Send, lose two nodes, still collect; the packet is then deleted and
  // cannot be stored again.
  run gateScenarioTest =
    init
      .then(send("p1", MAX_TTL, 0))
      .then(goDown("n1"))
      .then(goDown("n2"))
      .then(all { assert(liveFragments("p1") == 12), collect("p1") })
      .then(all { assert(tomb.get(("n3", "p1"))), assert(held.get(("n3", "p1")) == 0), comeBack("n1") })
      .then(all { assert(held.get(("n1", "p1")) == 4), lateDelete("n1", "p1") })
      .then(all { assert(not(canRestore("n3", "p1"))), tick(MAX_TTL) })
      .then(all { assert(safety), assert(not(tomb.get(("n3", "p1")))), tick(1) })

  // A packet nobody collects is gone at expiry.
  run expiryScenarioTest =
    init
      .then(send("p2", HOUR, 0))
      .then(tick(HOUR - 1))
      .then(all { assert(liveFragments("p2") == 20), tick(1) })
      .then(all { assert(liveFragments("p2") == 0), assert(not(canCollect("p2"))), tick(1) })

  // Nodes refuse a retention longer than 72 h or a creation time too far ahead.
  run acceptanceScenarioTest =
    init
      .then(all {
        assert(not(canSend("p1", MAX_TTL + 1, 0))),
        assert(not(canSend("p1", HOUR, MAX_SKEW + 1))),
        send("p1", HOUR, MAX_SKEW),
      })
      .then(all { assert(liveFragments("p1") == 20), tick(1) })
}
