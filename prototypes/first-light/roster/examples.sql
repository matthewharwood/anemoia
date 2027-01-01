-- Lantern Ward. Each SELECT stands alone against edition/LanternWard.sqlite3.
-- The front of the register. Swap the WHERE predicate to browse a different group.
SELECT class_type, name, portrait, appearance, birthday, birthplace, flower, planet, gem, stat_id
FROM roster WHERE tier='Root' ORDER BY crossing;

-- A permanent ID resolves the stats even if the display name or sort order changes.
-- First Light level ten and the tabletop starting HP have distinct units.
SELECT p.name, p.person_id, j.class_type, j.stat_id, s.hp AS base_hp, s.gain_hp,
       s.hp + 10*s.gain_hp AS level_10_hp, a.d20_hp, a.strength, a.dexterity,
       a.constitution, a.intelligence, a.wisdom, a.charisma
FROM person p JOIN class j USING (class_type) JOIN base_stats s USING (stat_id)
JOIN adventurer a USING (person_id) WHERE p.person_id='lw_nella';

-- One row per craft. Follow both branches, including the named specialist.
WITH RECURSIVE needs(job) AS (
  VALUES ('Gravekeeper')
  UNION
  SELECT e.prerequisite FROM needs n JOIN class_edges e ON e.result_class=n.job
)
SELECT s.parent_a, s.inherit_a, s.parent_b, s.inherit_b, j.class_type, p.name, j.depth
FROM needs n JOIN class j ON j.class_type=n.job
JOIN person p USING (class_type) JOIN study s USING (class_type)
ORDER BY j.depth, j.class_type;

-- Ask either order. Study is deterministic. The pool is a separate inheritance draw.
SELECT class_a, class_b, study_result, rule_kind, pool, guided_result
FROM pair_lookup
WHERE (class_a,class_b) IN (('Warrior','Cleric'),('Bard','Knight'),('Warrior','Mage'),('Mage','Warrior'));

-- Who changes when Nella comes home? Direction matters for these story hooks.
SELECT source,target,kind,shared_object,tension,after FROM ties
WHERE source_id='lw_nella' OR target_id='lw_nella' ORDER BY source,slot;

-- What is in a particular exported cell? Use stable keys after a user sorts a copy.
SELECT t.address, t.class_type AS row_key, t.field, t.type_name, t.storage, t.is_null, t.owner
FROM cell_types t WHERE t.address IN ('C2','J2')
UNION ALL
SELECT 'Monsters!'||address, name, field, type_name, storage, is_null, owner
FROM monster_cell_types WHERE address='I2';

-- All of a specialist's monsters, with separate chapter and proposed ratings.
SELECT p.name AS specialist, m.ward_class, m.name, m.element, m.secondary,
       s.hp, s.attack, s.defense, s.special_attack, s.special_defense, s.speed,
       g.fl_hp, g.fl_attack, g.ticks
FROM monster m JOIN person p ON m.ward_class=p.class_type
JOIN monster_stats s ON m.name=s.name LEFT JOIN chapter_creature g ON g.name=m.name
WHERE p.person_id='lw_nella' ORDER BY m.name;

-- The image and narrative for both visits to the same louse.
SELECT name,plate,part,title,story,memory,play,reveal,link
FROM field_plate WHERE name='Lamp louse' ORDER BY plate;

-- This query returns one row even for a pair with no recipe.
SELECT first,second,status,featured,ordered_pool,cost FROM keeper_lookup
WHERE (first,second) IN (('Lamp louse','Fern snail'),('Morning cat','Glasswing flight'),
                       ('Lamp louse','Lamp louse'),('Tiled swimmer','Crowned snail'));

-- Repeated slots are probabilities. Count them before taking a talent draw.
SELECT offspring,weight,total,round(100*probability,2) AS percent
FROM keeper_odds WHERE parent_a='Fern snail' AND parent_b='Lamp louse'
ORDER BY weight DESC;

-- All branches to Aster. UNION ALL retains the number of copies required on a successful route.
-- A visit keeps both witnesses. A weighted draw may require another attempt.
WITH RECURSIVE edges(name,parent) AS (
  SELECT name,source_a FROM monster_lineage
  UNION ALL SELECT name,source_b FROM monster_lineage
), tree(name) AS (
  VALUES ('Aster')
  UNION ALL
  SELECT e.parent FROM tree t JOIN edges e ON e.name=t.name
)
SELECT t.name,m.tier,count(*) AS appearances,m.source_a,m.source_b,m.path,m.odds
FROM tree t JOIN monsters m USING (name)
GROUP BY t.name,m.tier,m.source_a,m.source_b,m.path,m.odds,m.depth
ORDER BY m.depth,t.name;

-- Effects of every incoming element on a Light / Leaf creature, after cancellation.
SELECT move_element,shift,CASE shift WHEN -1 THEN 24*2/3 WHEN 1 THEN 24*3/2 ELSE 24 END AS damage
FROM monster_response WHERE name='Lantern snail' ORDER BY shift,move_element;

-- A mixed party test. Separate raw distinctness from the affinity-weighted measure.
SELECT a,b,body,habits,tactics,stats,individual,combined
FROM beast_comparison WHERE within='Yes' ORDER BY individual,a,b LIMIT 10;

-- Full relationship register. Composite child and parent fields use matching column order.
SELECT child,field,parent,parent_key FROM foreign_keys ORDER BY child,field;
