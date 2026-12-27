"""Executable design tests for the optional Afterimages. Uses no game or save files."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def read(name):
    return json.loads((ROOT / f"{name}.json").read_text())


SPEC = read('afterimages')
ARC = read('arc')
ECHOES = read('echoes')
RULES = {r['id']: r for r in SPEC['rules']}
NODES = {f'{b}{i}{j}': entry for b in range(1, 9)
         for i, chapter in enumerate(read(f'books/{b}')['chapters'], 1)
         for j, entry in enumerate(chapter['entries'], 1)}


class Walk:
    """A visit to a plate stands in for reaching the corresponding spot on foot."""
    def __init__(self, journal=None):
        self.log = json.loads(journal) if journal else {
            'story': [], 'seen': [], 'hours': [], 'bent': [], 'kept': []}
        self.spot = self.pose = None
        self.elapsed = 0

    def save(self):
        # Save observations and consequences, never a half-completed gesture.
        return json.dumps(self.log)

    def progress(self, stage):
        while len(self.log['story']) < stage:
            self.log['story'].append(ARC[len(self.log['story'])][3])

    def visit(self, key, hour=None):
        if key not in NODES or int(key[1]) > len(self.log['story']):
            return False
        if hour is not None:
            if key != '654' or hour not in range(5):
                return False
            self.mark('hours', hour)
        self.spot, self.pose, self.elapsed = key, None, 0
        self.mark('seen', key)
        return True

    def mark(self, field, value):
        if value not in self.log[field]:
            self.log[field].append(value)

    def begin(self, rule, gesture):
        if (self.pose or self.spot != rule['at'] or gesture != rule['do']
                or rule['id'] in self.log['bent'] or len(self.log['story']) < rule['open']
                or not set(rule['seen']).issubset(self.log['seen'])
                or len(self.log['hours']) < rule.get('hours', 0)
                or not set(rule.get('requires', [])).issubset(self.log['kept'])):
            return False
        self.pose, self.elapsed = rule['id'], 0
        return True

    def step(self, ticks, *, moved=False):
        if self.pose is None or ticks < 0:
            return False
        rule = RULES[self.pose]
        lo, hi = rule['ticks']
        self.elapsed += ticks
        if moved or self.elapsed > hi:
            self.pose = None
            return False
        if self.elapsed < lo:
            return False
        self.mark('bent', self.pose)
        self.pose = None
        return True

    def physics(self, rule):
        # Scalar direction for art and interaction, not a rigid-body simulation.
        return rule['law'][2 if rule['id'] in self.log['bent'] else 1]

    def collect(self, rule, act):
        if ([self.spot, act] != rule['return'] or rule['id'] not in self.log['bent']
                or rule['id'] in self.log['kept']):
            return False
        self.mark('kept', rule['id'])
        return True


def attempt(walk, rule, reverse=False):
    rid = rule['id']
    at, act = rule['at'], rule['do']
    end, reveal = rule['return']
    lo, hi = rule['ticks']
    walk.progress(rule['open'])
    assert not walk.collect(rule, reveal)
    assert walk.physics(rule) == rule['law'][1]
    for key in reversed(rule['seen']) if reverse else rule['seen']:
        assert walk.visit(key)
    if rule.get('hours'):
        for hour in [0, 1, 1]:
            assert walk.visit('654', hour)
        assert walk.visit(at) and not walk.begin(rule, act)
        assert walk.visit('654', 2)
    assert walk.visit('111') and not walk.begin(rule, act)
    assert walk.visit(at) and not walk.begin(rule, 'leave')
    before = walk.save()
    assert walk.begin(rule, act) and not walk.step(hi+1)  # late
    assert walk.begin(rule, act) and not walk.step(lo-1)
    assert not walk.step(0, moved=True)
    assert walk.begin(rule, act) and walk.visit('111') and not walk.step(lo)
    assert walk.visit(at) and walk.save() == before
    assert walk.begin(rule, act) and not walk.step(lo-1)
    walk = Walk(walk.save())
    assert not walk.step(1) and not walk.collect(rule, reveal)
    assert walk.visit(at) and walk.begin(rule, act) and walk.step(lo)
    walk = Walk(walk.save())
    assert walk.physics(rule) == rule['law'][2]
    assert walk.visit('111') and not walk.collect(rule, reveal)
    walk.progress(int(end[1]))
    assert walk.visit(end) and walk.collect(rule, reveal)
    walk = Walk(walk.save())
    assert rid in walk.log['kept'] and walk.visit(end) and not walk.collect(rule, reveal)
    assert walk.visit(at) and not walk.begin(rule, act)
    return walk


def test():
    assert len(RULES) == 10 and len(ECHOES) == len(ARC) == 8
    for i, r in enumerate(RULES.values()):
        nodes = set(r['seen'] + [r['at'], r['return'][0]])
        assert nodes.issubset(NODES) and all(NODES[k]['reveal'] for k in nodes)
        assert 0 < r['ticks'][0] <= r['ticks'][1] and r['law'][1] != r['law'][2]
        if i < 8:
            assert nodes == set(ECHOES[i][3]), r['id']
            cold = Walk()
            cold.progress(r['open'])
            assert cold.visit(r['at'])
            assert not cold.begin(r, r['do'])  # The trigger alone cannot grant an echo.
            attempt(Walk(), r)
        else:
            for omitted in r['requires']:
                near = Walk()
                near.progress(8)
                for key in r['seen'] + [r['at']]:
                    assert near.visit(key)
                for k in r['requires']:
                    if k != omitted:
                        near.mark('kept', k)
                assert not near.begin(r, r['do'])
        print(r['id'], ECHOES[i][0] if i < 8 else r['name'], '·', r['law'][0], r['law'][1], '→', r['law'][2])
    attempt(Walk(), RULES['I'], reverse=True)
    # No finite resource is consumed at 614, 654 or any other shared spot.
    for order in ['I II III IV V VI VII VIII IX X', 'VII VIII IV III V X VI I II IX']:
        w = Walk()
        for rid in order.split():
            w = attempt(w, RULES[rid])
        assert set(w.log['kept']) == set(RULES)
        assert w.log['seen'].count('614') == w.log['seen'].count('654') == 1
    clean = Walk()
    assert not clean.visit('882')
    clean.progress(8)
    assert not clean.log['kept'] and not clean.log['bent'] and clean.log['story'] == w.log['story']
    print('PASS · 8 isolated paths, 2 combined orders, reversible misses, reloads and a clean run')


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('Run without -O, which disables assertions.')
    test()
