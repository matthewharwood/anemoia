import { health, party, views, phase, type Trip } from './game/expedition.ts'

const keys = ['Space', 'L', 'R', 'D', 'U', 'X', 'E', 'G', 'A', 'C', 'J', 'T', 'M', 'B']
const reasons = ['', 'Run complete', 'Bag full', 'Returned early', 'Party exhausted']
const waves = ['Scout', 'Sentry', 'Guardian']
const paths = ['Central trail · Auto', 'Spring · +18 HP', 'Lantern · +20 guard']

function describe({ code, actor, amount, guardSpent }: Trip['events'][number]) {
  switch (code) {
    case 1:
      return party[actor] + ' struck for ' + amount
    case 2:
      return party[actor] + (amount ? ' lost ' + amount + ' HP' : ' blocked the blow')
    case 14:
    case 15: {
      const effect = code === 14 ? 'Guard' : 'Surge · guard'
      return effect + ' −' + guardSpent + ' · ' + party[actor] + (amount ? ' −' + amount + ' HP' : ' safe')
    }
    case 3:
      return waves[actor] + ' defeated · +' + amount + ' brass'
    case 4:
      return 'Ripple ' + amount + ' of 3 gathered'
    case 5:
      return 'Cup lifted · +' + amount + ' guard'
    case 6:
      return amount
        ? 'Spring · ' + party[actor] + ' regained ' + amount + ' HP'
        : 'Spring · Party at full health'
    case 7:
      return 'Lantern · +' + amount + ' guard'
    case 8:
      return reasons[actor]
    case 9:
      return amount ? 'Claimed ' + amount + ' brass' : 'Back at camp'
    case 10:
      return 'Rain gifted · A pair of cups remains'
    case 11:
      return waves[actor] + ' approaches'
    case 12:
      return paths[actor]
    case 13:
      return amount === 1
        ? 'Bestiary · Scout targeting revealed'
        : amount === 3
          ? 'Bestiary · Guardian trait revealed'
          : 'Bestiary · +2 damage unlocked'
    default:
      return ''
  }
}
export function controls(act: (id: number) => void) {
  const hud = document.createElement('section')
  hud.id = 'expedition'
  hud.setAttribute('aria-label', 'Expedition')
  function button(id: number) {
    return `<button type="button" data-action="${id}"><kbd>${keys[id - 1]}</kbd><span></span></button>`
  }
  hud.innerHTML = `
  <header>
    <div class="place"><small id="chapterNo"></small><h1 id="place"></h1></div>
    <div class="foe"><small id="encounter"></small><strong id="foeName"></strong><progress id="enemy"></progress>
      <button type="button" id="family" aria-controls="journal" aria-expanded="false"></button>
    </div>
    <nav>${button(10)}${button(12)}${button(11)}</nav>
  </header>
  <aside id="journal" hidden>
    <small>Field journal   /   Bestiary</small>
    <h2 id="record"></h2>
    <p id="count"></p>
    <dl id="milestones">
      <dt>1</dt><dd id="scout"></dd>
      <dt>3</dt><dd id="habit"></dd>
      <dt>6</dt><dd id="mastery"></dd>
    </dl>
    <p id="memory"></p>
    <section id="receipt" hidden>
      <hr/>
      <small>Last return</small>
      <div id="origin"></div>
      <div id="tally"></div>
    </section>
    <hr/>
    <h3>Choose a trail</h3>
    <p>The central trail runs automatically. Change trails freely before the guardian. At that fight’s start, Spring restores up to 18 HP to the most wounded living ally. Lantern gives 20 guard.</p>
    <p>Escape any time. Keep all brass, finds and bestiary progress. Reading keeps the wheel turning.</p>
    <h3>Choose a lead</h3>
    <p>Venn raises guard. Nella mends the most wounded ally. Copper shortens the wait between strikes. The leader draws most attacks.</p>
    <h3>A cup of rain</h3>
    <p>Lift the cup during a fight for 12 guard per ripple, up to 84 guard. Or save all three for a gift before you claim your brass. A pair of cups marks each gift. Holding loses only the unfinished ripple.</p>
    <p>Spend brass at camp for +2 to each strike.</p>
    <p id="notice"></p>
    <footer>${button(13)}<a href="?catch">First Catch ↗</a></footer>
  </aside>
  <div class="lower">
    <section class="party">
      <small id="guard"></small>
      ${party.map((name, i) => `<div><span id="name${i}">${name}</span><progress max="${health[i]}" id="bar${i}"></progress><span id="hp${i}"></span><span id="hit${i}"></span></div>`).join('')}
    </section>
    <div class="story">
      <small id="state"></small>
      <div id="history" role="log" aria-label="Recent events, newest first">
        <div id="event"></div><div id="recent"></div><div id="older"></div>
      </div>
      <div class="ripples"><i></i><i></i><i></i></div>
      <div id="wheel"></div>
    </div>
    <section class="purse">
      <small id="funds"></small>
      <span id="earn"></span><span id="bag"></span>
    </section>
    <div class="commands">
      ${[9, 2, 3, 5, 14, 7, 8, 6, 1, 4].map(button).join('')}
    </div>
  </div>
  <output id="warning"></output>`
  document.querySelector('#stage')!.append(hud)
  const find = (id: string) => document.getElementById(id)!
  const write = (id: string, value: string) => {
    const el = find(id)
    if (el.textContent !== value) el.textContent = value
  }
  const buttons = keys.map((_, i) => hud.querySelector<HTMLButtonElement>('[data-action="' + (i + 1) + '"]')!)
  function label(n: number, text: string, show = true, enabled = true) {
    const b = buttons[n - 1]
    b.hidden = !show
    b.disabled = !enabled
    if (b.lastChild!.textContent !== text) b.lastChild!.textContent = text
  }
  const journal = find('journal')
  const family = find('family')
  const commands = hud.querySelector<HTMLElement>('.commands')!
  buttons[13].title = 'Cycle trails before the guardian. Auto, Spring (+18 HP) or Lantern (+20 guard).'
  buttons[5].title = 'Escape without penalty. Keep all brass, finds and progress.'
  family.onclick = () => command(11)
  function command(n: number) {
    const b = buttons[n - 1]
    if (b?.hidden || b?.disabled) return
    if (n === 11) {
      journal.hidden = !journal.hidden
      b.setAttribute('aria-expanded', String(!journal.hidden))
      family.setAttribute('aria-expanded', String(!journal.hidden))
      if (!journal.hidden) journal.scrollTop = 0
    }
    act(n)
  }
  buttons.forEach((b, i) => (b.onclick = () => command(i + 1)))
  window.addEventListener('keydown', (e) => {
    if (hud.inert || e.ctrlKey || e.metaKey || e.altKey || e.repeat) return
    if (e.code === 'Escape' && !journal.hidden) return command(11)
    const n =
      e.code === 'Space' ? 1 : /^[1-9]$/.test(e.key) ? Number(e.key) : keys.indexOf(e.key.toUpperCase()) + 1
    if (n) {
      e.preventDefault()
      command(n)
    }
  })
  const gauges = hud.querySelectorAll<HTMLElement>('.ripples i')
  function draw(s: Trip, view: number, speed: number, muted: boolean) {
    const camp = s.mode === 0,
      claim = s.mode === 3,
      journey = !camp && !claim
    const price = 12 + s.rank * 5
    const run = s.limit === 0 ? 'Full bag' : s.limit === 1 ? '1 run' : '3 runs'
    const lead = party[s.lead]
    write('chapterNo', 'ANEMOIA   /   ' + String(s.stage + 1).padStart(2, '0') + ' OF 08')
    write('place', s.place)
    write('encounter', camp ? 'Guardian' : waves[s.wave] + '   /   ' + s.foe + ' of ' + s.max + ' HP')
    write('foeName', s.boss)
    write('family', 'Bestiary · ' + (s.seen >= 6 ? '+2 damage' : s.seen + ' / 6 wins'))
    const enemy = find('enemy') as HTMLProgressElement
    enemy.max = s.max
    enemy.value = camp ? s.max : s.foe
    write('guard', 'Party   /   ' + (camp ? 0 : s.shield) + ' guard')
    party.forEach((name, i) => {
      write('name' + i, (s.lead === i ? '◆ ' : '') + name)
      ;(find('bar' + i) as HTMLProgressElement).value = s.hp[i]
      write('hp' + i, String(s.hp[i]))
      write('hit' + i, (camp ? 0 : s.hits[i]) + ' hit' + (!camp && s.hits[i] === 1 ? '' : 's'))
    })
    const details = camp
      ? run
      : claim
        ? s.wins + (s.wins === 1 ? ' run cleared' : ' runs cleared')
        : (s.foe ? 'Fight ' + (s.wave + 1) + ' of 3' : 'Crossing') + '   /   ' + run
    write('state', phase[s.mode] + '   /   ' + details)
    const lines = s.events.map(describe)
    write('event', lines[0] || (camp ? 'Ready for the trail' : claim ? reasons[s.reason] : 'Gathering rain'))
    write('recent', lines[1] || 'Scout · Sentry · Guardian')
    write('older', lines[2] || 'Escape anytime and keep all finds')
    const completed = camp ? 0 : s.ripples
    const progress = completed < 3 && !camp && !s.kept ? s.wheel / [300, 240, 210][completed] : 0
    gauges.forEach((el, i) =>
      el.style.setProperty('--fill', 100 * (i < completed ? 1 : i === completed ? progress : 0) + '%'),
    )
    const canGift = claim && completed === 3 && !s.kept && !s.gifted
    let wheel = completed + ' / 3 ripples' + (s.mode === 2 ? ' · Wheel held' : '')
    if (camp)
      wheel = ['Stronger guard', 'Stronger healing', 'Quicker strikes'][s.lead] + ' with ' + lead + ' leading'
    else if (s.kept === 2) wheel = 'Gift given · ' + s.memory
    else if (s.kept) wheel = 'Cup lifted for guard'
    else if (canGift) wheel = 'Gift the rain before leaving'
    else if (claim && s.gifted) wheel = 'Gift given on an earlier visit'
    else if (completed === 3)
      wheel = s.gifted ? 'Sealed cup · Lift for guard' : 'Sealed cup · Keep for a gift'
    write('wheel', wheel)
    write('funds', s.brass + ' brass   /   Rank ' + s.rank)
    write('earn', claim && !s.pending ? 'No reward' : '+' + s.pending + ' pending')
    write('bag', s.bag + ' / 9 bag')
    label(
      1,
      claim
        ? s.pending
          ? 'Claim ' + s.pending + ' brass'
          : 'Back to camp'
        : ['Start', 'Hold', 'Resume'][s.mode],
    )
    label(2, 'Lead · ' + lead, camp)
    label(3, run, camp)
    label(4, 'Next →', camp && s.opened > 0)
    label(5, s.rank === 8 ? 'Max rank' : 'Upgrade · ' + price, camp, s.rank < 8 && s.brass >= price)
    label(6, 'Escape · keep all', journey)
    const guard = Math.min(84 - s.shield, completed * 12)
    label(7, 'Lift · +' + guard + ' guard', journey && !s.kept, guard > 0 && s.foe > 0)
    label(8, 'Gift rain', canGift)
    label(9, '← Prev', camp && s.opened > 0)
    label(10, views[view])
    label(11, journal.hidden ? 'Journal' : 'Close')
    label(12, '×' + speed)
    label(13, muted ? 'Sound off' : 'Sound on')
    label(14, paths[s.path], journey && s.wave < 2)
    commands.classList.toggle('travelling', journey && s.wave < 2 && !s.kept)
    write('warning', s.notice)
    if (!journal.hidden) {
      write('record', s.boss)
      write(
        'count',
        s.seen +
          (s.seen === 1 ? ' encounter won' : ' encounters won') +
          ' · ' +
          s.clears +
          (s.clears === 1 ? ' run cleared' : ' runs cleared'),
      )
      write(
        'scout',
        s.seen >= 1 ? 'Scouts target the lead. Every third hit targets the next ally.' : 'Scout targeting',
      )
      write('habit', s.seen >= 3 ? s.trick : 'Guardian trait')
      write('mastery', (s.seen >= 6 ? 'Active · ' : '') + 'Permanent +2 damage against this family')
      for (const [i, goal] of [1, 3, 6].entries())
        find('milestones').children[2 * i].classList.toggle('known', s.seen >= goal)
      write('memory', s.gifted ? s.memory : 'No gift yet.')
      const r = s.receipt
      find('receipt').hidden = !r
      if (r) {
        write('origin', r.origin + ' · ' + reasons[r.outcome])
        write(
          'tally',
          [
            r.runs + (r.runs === 1 ? ' run' : ' runs'),
            r.finds + (r.finds === 1 ? ' find' : ' finds'),
            r.reward + ' brass',
            ['Cup unused', 'Cup lifted', 'Rain gifted'][r.cup],
          ].join(' · '),
        )
      }
      write('notice', s.notice)
    }
  }
  return draw
}
