"""Regression tests for renames, table order and stable key joins. No files are mutated."""
import sqlite3
import unittest
from unittest.mock import patch
import rules, database
from distance import audit

class IdentityTests(unittest.TestCase):
    def setUp(self):
        self.rows=database.expand()
        self.original=rules.read
        self.labels={'lw_nella':'Renamed Nella','lw_lucia':'Lucinda','lw_venn':'Véna'}

    def shuffled(self,table):
        rows=self.original(table)
        if table=='people':
            for r in rows:
                r['name']=self.labels.get(r['person_id'],r['name'])
        return rows if table in ('classes','orrery') else list(reversed(rows))

    def test_authoring_joins(self):
        with patch.object(rules,'read',self.shuffled),patch.object(database,'read',self.shuffled):
            fresh=database.expand()
            self.assertEqual(len(fresh),36)
            for a,b in zip(self.rows,fresh):
                self.assertEqual(self.labels.get(a['person_id'],a['name']),b['name'])
                for f in a.keys()-{'name','friend_a','friend_b'}:
                    self.assertEqual(a[f],b[f],(a['person_id'],f))
            c=database.create(sqlite3.connect(':memory:'),fresh,audit(fresh))
            links=[x for x in c.tables['ties'] if x['source_id']=='lw_nella']
            self.assertEqual(links[0]['target'],'Véna')
            self.assertEqual([x['slot'] for x in links],[1,2])
            c.db.close()

    def test_database_joins(self):
        c=database.create(sqlite3.connect(':memory:'),self.rows,audit(self.rows))
        q=c.db
        q.execute("UPDATE person SET name='Lucinda' WHERE person_id='lw_lucia'")
        person=q.execute("SELECT * FROM roster WHERE name='Lucinda'").fetchone()
        self.assertEqual((person['person_id'],person['stat_id']),('lw_lucia','fl_duelist'))
        self.assertEqual(q.execute("SELECT count(*) FROM ties WHERE source='Lucinda'").fetchone()[0],2)
        self.assertFalse(q.execute('PRAGMA foreign_key_check').fetchall())
        q.close()

if __name__=='__main__':
    unittest.main()
