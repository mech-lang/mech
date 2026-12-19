"""Replay safeguards, using synthetic observations only in memory."""
import copy
import unittest
from unittest.mock import patch

import scale_report as report
from scale_once import coverage
from scale_screen import jobs
from scale_run import HERE, REVISION, SEED, TIMEOUT, BLOCKS, CACHE, DATASETS, LANES, mini, schedule, sha


def fixture():
    plan = dict(revision=REVISION, seed=SEED, timeout=TIMEOUT, blocks=BLOCKS, draws=5000, cache=CACHE,
                scripts={k:sha(HERE/k) for k in ('scale_run.py','scale_build.py','stream_preflight.py','check_stream.rs')},
                build={'cases':[dict(name=n,size=s,entry='a',whole='b',app='c',cells=1,shapes=[[1,1]])
                                for s in DATASETS for n in mini]})
    return dict(plan=plan,events=[])


def append(data, job):
    b, r, rec, lane, order = job
    n, s = rec['name'], rec['size']
    key = f'{b}/{r}/{s}/{n}/{lane}'
    data['events'].append(dict(id=key,status='start'))
    data['events'].append(dict(id=key,status='ok',block=b,rotation=r,size=s,name=n,lane=lane,
         order=order,input='f',outputs={'C':'o','Mech':'m'},validation=dict(cells=1),
         seconds={'C':1.0,'Mech':0.5+b/100 if lane=='entry' else 1.2}))


class ScaleTests(unittest.TestCase):
    def test_prefix_and_resumption(self):
        data = fixture()
        jobs = iter(schedule(data['plan']))
        append(data, next(jobs))
        first = copy.deepcopy(data['events'])
        data['events'][1] = dict(id=first[0]['id'],status='interrupted')
        data['events'].extend(first)
        append(data,next(jobs))
        report.replay(data)
        self.assertIsNone(report.summary(data)['medium']['statistics'])
        for field, value in [('id','wrong'), ('input','other'), ('order',[]),
                             ('validation',{'cells':0}), ('seconds',{'C':0.0,'Mech':1.0})]:
            bad = copy.deepcopy(data)
            bad['events'][-1][field] = value
            with self.assertRaises(ValueError):
                report.replay(bad)

    def test_failure_retained(self):
        data = fixture()
        jobs = iter(schedule(data['plan']))
        append(data,next(jobs))
        data['events'][-1].update(status='failed',error='timeout')
        append(data,next(jobs))
        _, errors, _ = report.replay(data)
        self.assertEqual(list(errors.values()),['timeout'])

    def test_coverage_only(self):
        plan = fixture()['plan']
        jobs = list(schedule(coverage(plan)))
        keys = {(r['size'],r['name'],lane) for b,i,r,lane,_ in jobs if b==i==0}
        self.assertEqual(len(keys),len(DATASETS)*len(mini)*len(LANES))
        self.assertEqual(len(keys),len(jobs))

    def test_entry_screen(self):
        data = fixture()
        initial = iter(schedule(data['plan']))
        append(data,next(initial))
        append(data,next(initial))
        first = data['events'][1]['name']
        interrupted = next(initial)
        append(data,interrupted)
        data['events'][-1]['status']='interrupted'
        postponed = [interrupted[2]['size'],interrupted[2]['name']]
        data['screen'] = dict(controller=sha(HERE/'scale_screen.py'),lane='entry',
                              prior_events=len(data['events']),deferred=postponed,timeout=None)
        for job in jobs(data['plan'],data['screen']):
            self.assertEqual(job[3],'entry')
            if job[2]['size']!='medium' or job[2]['name']!=first:
                append(data,job)
        samples, errors, _ = report.replay(data)
        self.assertFalse(errors)
        self.assertEqual(len(samples),91)
        self.assertEqual(data['events'][-1]['name'],postponed[1])
        self.assertTrue(all(len(group)==1 for group in samples.values()))
        data['screen']['deferred'] = ['medium','unrelated']
        with self.assertRaises(ValueError):
            report.replay(data)

    def test_terminated_pair(self):
        data = fixture()
        append(data,next(iter(schedule(data['plan']))))
        obs = data['events'][-1]
        obs.update(status='failed',error='exit -15 ',seconds={'C':1.0},outputs={'C':'o'})
        samples,errors,_ = report.replay(data)
        self.assertFalse(samples)
        self.assertEqual(report.failure_label(next(iter(errors.values()))),'Stopped')
        self.assertEqual(report.failure_label('exit 1'),'Failed')
        self.assertEqual(report.failure_label('timed out'),'Timed out')

    def test_counterbalanced(self):
        data = fixture()
        counts = {}
        for b, rotation, rec, lane, order in schedule(data['plan']):
            key = (b,rec['size'],rec['name'],lane)
            if rotation:
                self.assertEqual(counts.pop(key),order[::-1])
            else:
                self.assertNotIn(key,counts)
                counts[key]=order
        self.assertFalse(counts)

    def test_final_analysis(self):
        # Exercise the production bootstrap on one synthetic complete case per size.
        data = fixture()
        names = list(mini)[:1]
        data['plan']['build']['cases'] = [r for r in data['plan']['build']['cases'] if r['name'] in names]
        for job in schedule(data['plan']):
            append(data,job)
        with patch.object(report,'mini',names):
            result = report.summary(data)
        for size in DATASETS:
            stats = result[size]['statistics']['cases'][names[0]]
            self.assertLess(stats['entry']['simultaneous'][1],1)
            self.assertGreater(stats['whole']['after'][1],1)
            self.assertIsNone(stats['whole']['simultaneous'])


if __name__=='__main__':
    unittest.main()
