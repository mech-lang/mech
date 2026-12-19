"""Relate separately sampled AArch64 SIMD loops to the executables actually timed."""
import argparse
from collections import Counter
from pathlib import Path

from scale_progress import check, unpack


def reached(profile):
    code = dict(profile['assembly'])
    check(list(code) == list(range(0, profile['limit'] - profile['address'], 4)),
          'incomplete disassembly')
    samples = Counter()
    for offset, count in profile['pc']:
        check(count > 0 and offset in code, 'sample outside the linked routine')
        samples[offset] += count
    for end, branch in code.items():
        if not branch.startswith(('b.lo\t', 'b.ne\t', 'b.lt\t', 'b\t')):
            continue
        start = int(branch.split()[-1], 0) - profile['address']
        if start not in code or start >= end:
            continue
        offsets = range(start, end + 4, 4)
        counts = Counter(code[at].split()[0] for at in offsets)
        hits = sum(samples[at] for at in offsets)
        # A register copy on a continuing edge can invert the condition:
        # exit if done, move the carried vector, jump to the loop header.
        # Count that continuing path only when the single conditional
        # branch exits past the backedge and no other control intervenes.
        exits = [code[at] for at in offsets if code[at].startswith('b.')]
        split = branch.startswith('b\t')
        if (not hits or len(exits) != 1 or counts['b'] != int(split)
                or any(counts[k] for k in ('bl', 'blr', 'br', 'ret', 'cbz', 'cbnz', 'tbz', 'tbnz'))):
            continue
        if split and int(exits[0].split()[-1], 0) - profile['address'] <= end:
            continue
        fp = sum(v for k, v in counts.items() if k.startswith('f') and k.endswith('.2d'))
        if fp:
            # Paired transfers count as one instruction but two vector
            # registers. Exclude scalar and address-register accesses.
            transfers = Counter(row[0] for at in offsets
                                if len(row := code[at].split()) > 1 and row[1].startswith('q'))
            yield dict(start=start, end=end, samples=hits, fp=fp, fused=counts['fmla.2d'],
                       loads=transfers['ldr'] + transfers['ldur'] + 2*transfers['ldp'],
                       stores=transfers['str'] + transfers['stur'] + 2*transfers['stp'],
                       paired_loads=transfers['ldp'], paired_stores=transfers['stp'],
                       extracts=counts['ext.16b'], split_backedge=split, total=sum(counts.values()))


def report(data):
    records = set()
    for group in data['groups']:
        plan = group['plan']
        for actor in ('before', 'after'):
            for record in plan['builds'][actor]['cases']:
                for sample in group['events']:
                    if (sample['status'] != 'ok' or sample['size'] != record['size']
                            or record['name'] != plan['name']):
                        continue
                    records.add((record['app'], sample['input'], sample['outputs'][actor]))
    found = 0
    for label, profile in sorted(data['extras'].items()):
        if not isinstance(profile, dict) or 'assembly' not in profile:
            continue
        check((profile['app'], profile['input'], profile['output']) in records,
              ('unmatched profile', label))
        loops = list(reached(profile))
        check(loops, ('no sampled SIMD backedge', label))
        print(label, 'sampled SIMD loops', sum(r['samples'] for r in loops),
              'symbol samples', sum(count for _, count in profile['pc']))
        for loop in loops:
            print(loop)
        found += 1
    check(found, 'no profiles')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('archive', type=Path)
    report(unpack(parser.parse_args().archive))
