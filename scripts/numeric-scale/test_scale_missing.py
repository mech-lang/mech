"""A coverage pass can populate only missing cells of a frozen build."""
import copy
from pathlib import Path
import unittest
from unittest.mock import patch

import scale_progress as progress
from scale_run import CACHE, SEED, schedule, sha


class Coverage(unittest.TestCase):
    def setUp(self):
        self.key = ('large', 'example')
        self.values = {self.key: {'entry': 1.25}}
        row = dict.fromkeys(progress.CONTROLS, 'same')
        row.update(size=self.key[0], name=self.key[1], cells=2, shapes=[[2,1]],
                   object='compiled', app='linked')
        plan = dict(build=dict(cases=[row]), revision='c'*40, seed=SEED, blocks=0,
                    cache=CACHE, timeout=None, missing=[[*self.key, 'whole']],
                    runner=sha(Path(__file__).with_name('scale_run.py')),
                    controller=sha(Path(__file__).with_name('scale_missing.py')))
        self.identities = progress.applications(plan['build'])
        job, = [job for job in schedule(plan) if job[3]=='whole']
        event_id = '0/0/large/example/whole'
        observation = dict(id=event_id, size='large', name='example', lane='whole',
                           started=1, finished=2, order=job[4], status='ok',
                           input='i', outputs=dict(C='x', Mech='y'),
                           validation=dict(cells=2), seconds=dict(C=1, Mech=1.1))
        self.data = dict(plan=plan, events=[dict(id=event_id, status='start', started=1), observation])
        evidence = (row, ('i', observation['outputs'], observation['validation']))
        self.old = copy.deepcopy({self.key: evidence})

    def check_group(self, group):
        with patch.object(progress, 'surveyed_outputs', return_value=self.old):
            progress.fill_missing(group, self.identities, self.values)

    def test_add_one_loss(self):
        self.check_group(self.data)
        self.assertEqual(self.values[self.key], {'entry': 1.25, 'whole': 1.1})
        with self.assertRaises(ValueError):
            self.check_group(self.data)

    def test_no_substitution(self):
        for change in ('whole', 'app', 'object', 'source'):
            group = copy.deepcopy(self.data)
            group['plan']['build']['cases'][0][change] = 'different'
            with self.assertRaises(ValueError):
                self.check_group(group)
        for key, value in (('order',[]), ('input','wrong'), ('lane','entry'),
                           ('status','failed'), ('seconds',dict(C=0, Mech=1))):
            group = copy.deepcopy(self.data)
            group['events'][1][key] = value
            with self.assertRaises(ValueError):
                self.check_group(group)
        self.assertEqual(self.values[self.key], {'entry': 1.25})

    def test_extra_measurement(self):
        self.data['events'] *= 2
        with self.assertRaises(ValueError):
            self.check_group(self.data)
        self.assertEqual(self.values[self.key], {'entry': 1.25})

    def test_interrupted_measurement(self):
        self.data['events'].pop()
        with self.assertRaises(ValueError):
            self.check_group(self.data)
        self.assertEqual(self.values[self.key], {'entry': 1.25})


if __name__ == '__main__':
    unittest.main()
