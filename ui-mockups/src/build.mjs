import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const htmlDir = path.resolve(here, '../html');
fs.mkdirSync(htmlDir, { recursive: true });

/* Hand-picked, stroke-based icon set (Lucide-style geometry). */
const P = {
  brand: '<circle cx="12" cy="12.6" r="7.3"/><path d="M12 8.3v4.6l3 1.8"/><path d="m7.2 4.6-1.7-1.7M16.8 4.6l1.7-1.7"/>',
  home: '<path d="m3 10.6 9-7.2 9 7.2"/><path d="M5.5 9.3V20h13V9.3"/><path d="M9.7 20v-5.7h4.6V20"/>',
  overview: '<rect x="3" y="3" width="7" height="9" rx="2"/><rect x="14" y="3" width="7" height="5" rx="2"/><rect x="14" y="12" width="7" height="9" rx="2"/><rect x="3" y="16" width="7" height="5" rx="2"/>',
  repeat: '<path d="m17 2 4 4-4 4"/><path d="M3 11V9.8A3.8 3.8 0 0 1 6.8 6H21"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1.2a3.8 3.8 0 0 1-3.8 3.8H3"/>',
  calendar: '<rect x="3" y="4.5" width="18" height="17" rx="3"/><path d="M16 2.8v3.4M8 2.8v3.4M3 10h18"/><path d="M8 14.3h.01M12 14.3h.01M16 14.3h.01M8 17.7h.01M12 17.7h.01"/>',
  sliders: '<path d="M21 4h-7M10 4H3M21 12h-9M8 12H3M21 20h-5M12 20H3"/><path d="M14 2v4M8 10v4M16 18v4"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  minus: '<path d="M5 12h14"/>',
  x: '<path d="M6 6l12 12M18 6 6 18"/>',
  check: '<path d="m5 12.5 4.4 4.4L19 7.2"/>',
  'chevron-down': '<path d="m6 9 6 6 6-6"/>',
  'chevron-up': '<path d="m6 15 6-6 6 6"/>',
  'chevron-right': '<path d="m9 6 6 6-6 6"/>',
  'chevron-left': '<path d="m15 6-6 6 6 6"/>',
  star: '<path d="M12 2.9 14.8 8.5l6.2.9-4.5 4.4 1.1 6.1L12 17l-5.6 2.9 1.1-6.1L3 9.4l6.2-.9L12 2.9Z"/>',
  bell: '<path d="M18 8.5A6 6 0 0 0 6 8.5c0 6.8-2.7 8.5-2.7 8.5h17.4S18 15.3 18 8.5Z"/><path d="M13.8 20.5a2.1 2.1 0 0 1-3.6 0"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7.2v5l3.1 1.9"/>',
  droplet: '<path d="M12 2.6c3.1 3.7 6.7 7.4 6.7 11.4a6.7 6.7 0 0 1-13.4 0c0-4 3.6-7.7 6.7-11.4Z"/><path d="M9.2 15.5c.4 1.2 1.3 2 2.6 2.2"/>',
  eye: '<path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/>',
  activity: '<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>',
  book: '<path d="M2 5a12 12 0 0 1 10 2.3A12 12 0 0 1 22 5v14.5A12 12 0 0 0 12 21.7 12 12 0 0 0 2 19.5Z"/><path d="M12 7.3v14.4"/>',
  ticket: '<path d="M2 9a3 3 0 0 0 0 6v4a1 1 0 0 0 1 1h18a1 1 0 0 0 1-1v-4a3 3 0 0 0 0-6V5a1 1 0 0 0-1-1H3a1 1 0 0 0-1 1Z"/><path d="M13 5v2M13 17v2M13 11v2"/>',
  volume: '<path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="M15.5 8.5a5 5 0 0 1 0 7M18.5 5.5a9 9 0 0 1 0 13"/>',
  play: '<path d="m8 5 11 7-11 7V5Z" fill="currentColor" stroke="none"/>',
  trash: '<path d="M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6M10 11v5M14 11v5"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 7.8h.01"/>',
  history: '<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7.2v5l3 2"/>',
  shield: '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z"/><path d="m9 12 2 2 4-4"/>',
  folder: '<path d="M3 7a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/>',
  sparkles: '<path d="m12 3 1.3 3.9L17.3 8l-4 1.2L12 13l-1.3-3.8L6.7 8l4-1.1Z"/><path d="m19 14 .7 2.1 2.2.7-2.2.7L19 19.6l-.7-2.1-2.2-.7 2.2-.7Z"/><path d="m5 13 .6 1.7 1.8.6-1.8.6L5 17.6l-.6-1.7-1.8-.6 1.8-.6Z"/>',
  monitor: '<rect x="2.5" y="4" width="19" height="13" rx="2.5"/><path d="M8 21h8M12 17v4"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.42 1.42M17.65 17.65l1.42 1.42M2 12h2M20 12h2M4.93 19.07l1.42-1.42M17.65 6.35l1.42-1.42"/>',
  moon: '<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z"/>',
  power: '<path d="M12 2v10"/><path d="M18.36 6.64a9 9 0 1 1-12.73 0"/>',
  pause: '<path d="M8 5v14M16 5v14"/>',
  edit: '<path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
  wifi: '<path d="M2.5 8.5a15 15 0 0 1 19 0"/><path d="M5.7 12.2a10 10 0 0 1 12.6 0"/><path d="M8.8 15.7a5.1 5.1 0 0 1 6.4 0"/><circle cx="12" cy="19" r="1" fill="currentColor" stroke="none"/>',
  battery: '<rect x="2" y="8" width="17" height="9" rx="2"/><path d="M22 11v3"/><rect x="4.5" y="10.5" width="10" height="4" rx=".7" fill="currentColor" stroke="none"/>',
  gift: '<rect x="3" y="8" width="18" height="4" rx="1"/><path d="M12 8v13M5 12v7a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-7"/><path d="M7.5 8a2.5 2.5 0 0 1 0-5C11 3 12 8 12 8s1-5 4.5-5a2.5 2.5 0 0 1 0 5"/>',
  cup: '<path d="M4 8h13v6a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5Z"/><path d="M17 10h1.7a2.5 2.5 0 0 1 0 5H17M8 3v2M12 3v2"/>',
  arrowright: '<path d="M5 12h14M13 6l6 6-6 6"/>',
};

function icon(name, extra = '') {
  return `<svg class="icon ${extra}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${P[name] || P.info}</svg>`;
}

const DAY_LABELS = ['一', '二', '三', '四', '五', '六', '日'];
function days(selected) {
  return `<div class="days">${DAY_LABELS.map((d, i) => `<span class="day ${selected.includes(i) ? 'on' : ''}">${d}</span>`).join('')}</div>`;
}
const ALL = [0, 1, 2, 3, 4, 5, 6];
const WORKDAYS = [0, 1, 2, 3, 4];
const WEEKEND = [5, 6];

function sidebar(active) {
  const item = (key, label, href, iconName, count = '') => `
    <div class="nav-item ${active === key ? 'active' : ''}">
      ${icon(iconName)}
      <span>${label}</span>
      ${count ? `<span class="nav-count">${count}</span>` : ''}
    </div>`;
  return `
  <aside class="sidebar">
    <div class="brand">
      <div class="brand-mark">${icon('brand')}</div>
      <div>
        <div class="brand-name">此刻</div>
        <div class="brand-sub">MOMENT</div>
      </div>
    </div>
    <div class="nav-label">工作台</div>
    <nav class="nav">
      ${item('today', '今日', '', 'home')}
      ${item('overview', '提醒总览', '', 'overview', '9')}
      ${item('periodic', '周期提醒', '', 'repeat', '4')}
      ${item('onetime', '一次性提醒', '', 'calendar', '5')}
    </nav>
    <div class="side-gap"></div>
    <div class="side-settings">
      <nav class="nav">${item('settings', '设置', '', 'sliders')}</nav>
    </div>
  </aside>`;
}

function page({ no, theme = 'light', active, label, body, right = '静态样式示意 · 弹窗、动效与最终细节以程序实际效果为准', overlay = '' }) {
  const dark = theme === 'dark';
  return `<!doctype html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=1600, initial-scale=1">
  <title>此刻 · ${label}</title>
  <link rel="stylesheet" href="../src/styles.css">
</head>
<body>
  <div class="stage ${dark ? 'dark' : ''}">
    <div class="window" data-theme="${theme}">
      ${sidebar(active)}
      <main class="main">
        <div class="window-controls">
          <div class="win-btn">${icon('minus')}</div>
          <div class="win-btn close">${icon('x')}</div>
        </div>
        <div class="content">
          ${body}
        </div>
      </main>
      ${overlay}
    </div>
    <div class="caption">
      <div class="cap-left">
        <span class="cap-no">NO.${no}</span><span class="cap-divider"></span><span>${label}</span>
      </div>
      <div class="cap-right">${right}</div>
    </div>
  </div>
</body>
</html>`;
}

/* ------------------------------------------------------------------ */
/* 01 / 07 — Today                                                     */
/* ------------------------------------------------------------------ */
const tasks = [
  { title: '整理 Q4 项目复盘，发给团队', star: true },
  { title: '确认周末体检的预约时间', star: true },
  { title: '给妈妈回个电话，问问近况', star: false },
  { title: '买一盆小绿植放在书桌旁', star: false },
  { title: '整理下周的会议安排', star: false },
];

function taskRow(t) {
  return `
  <div class="task ${t.star ? 'important' : ''}">
    <span class="task-title">${t.title}</span>
    <span class="task-star ${t.star ? 'on' : ''}">${icon('star')}</span>
    <span class="task-check">${icon('check')}</span>
  </div>`;
}

function todayPage() {
  return `
  <header class="today-head">
    <div>
      <div class="eyebrow today-eyebrow">
        <span class="dot"></span><span>今天</span><span class="sep"></span><span class="light">2026 年</span>
      </div>
      <div class="today-date-row">
        <h1>12月19日</h1>
        <span class="weekday-badge">星期六</span>
        <div class="date-nav">
          <span class="round-btn">${icon('chevron-left')}</span>
          <span class="today-pill">${icon('calendar')}今天</span>
          <span class="round-btn">${icon('chevron-right')}</span>
        </div>
      </div>
      <p class="today-greeting">晚上好，今天有 <strong>2 件重要任务</strong>，慢慢来。</p>
    </div>
    <div class="today-status">
      <div class="clock-pill">${icon('clock')}<strong>20:25</strong></div>
      <div class="progress-pill">
        <div class="ring">
          <svg viewBox="0 0 42 42" aria-hidden="true">
            <circle class="ring-bg" cx="21" cy="21" r="17"></circle>
            <circle class="ring-val" cx="21" cy="21" r="17" stroke-dasharray="40.1 106.8"></circle>
          </svg>
          <span class="ring-label">3/8</span>
        </div>
        <div class="progress-copy"><strong>今日进度</strong><span>已完成 3 项</span></div>
      </div>
    </div>
  </header>

  <div class="today-layout">
    <section class="card task-card">
      <div class="task-card-head">
        <div class="task-card-title">
          <h2>今日清单</h2>
          <span class="count-badge">5 项待完成</span>
        </div>
        <div class="task-card-hint">${icon('star')} 标星的任务排在最前</div>
      </div>

      <div class="add-task">
        <span class="add-task-plus">${icon('plus')}</span>
        <span class="add-task-text">添加一条今天要做的事…</span>
        <span class="keycap">Enter</span>
      </div>

      <div class="yesterday-row">
        <span class="yesterday-icon">${icon('history')}</span>
        <strong>昨日未完成</strong>
        <span class="yesterday-count">2</span>
        <span class="yesterday-note">已折叠，点开查看</span>
        ${icon('chevron-down', 'chev')}
      </div>

      <div class="task-list">
        ${tasks.map(taskRow).join('')}
      </div>

      <div class="completed-row">
        <span class="completed-icon">${icon('check')}</span>
        <strong>已完成</strong>
        <span class="completed-count">3 项</span>
        <span class="expand-hint">展开查看</span>
        ${icon('chevron-down', 'chev')}
      </div>
    </section>

    <aside class="today-side">
      <section class="next-card">
        <div class="next-top">
          <span class="next-eyebrow">${icon('bell')} 下一次提醒</span>
          <span class="next-eta">还有 5 分钟</span>
        </div>
        <div class="next-main">
          <div class="next-icon">${icon('droplet')}</div>
          <div>
            <h3 class="next-title">喝水提醒</h3>
            <p class="next-message">该喝水啦，给身体补一点水。</p>
          </div>
        </div>
        <div class="next-bottom">
          <div class="next-time"><strong>20:30</strong><span>今天</span></div>
          <div class="next-meta">每天 · 每 30 分钟<br>19:00–21:30</div>
        </div>
      </section>

      <section class="card agenda-card">
        <div class="agenda-head">
          <h3>接下来</h3>
          <span class="agenda-link">查看全部 ${icon('chevron-right')}</span>
        </div>
        <div class="agenda-list">
          <div class="agenda-row tone-orange">
            <span class="agenda-icon">${icon('droplet')}</span>
            <div class="agenda-copy"><strong>喝水提醒</strong><span>周期提醒 · 每天</span></div>
            <div class="agenda-side"><strong>20:30</strong><span>5 分钟后</span></div>
          </div>
          <div class="agenda-row tone-blue">
            <span class="agenda-icon">${icon('book')}</span>
            <div class="agenda-copy"><strong>周末慢读</strong><span>周期提醒 · 周末</span></div>
            <div class="agenda-side"><strong>20:45</strong><span>20 分钟后</span></div>
          </div>
          <div class="agenda-row tone-amber">
            <span class="agenda-icon">${icon('ticket')}</span>
            <div class="agenda-copy"><strong>演唱会门票开抢</strong><span>一次性提醒 · 仅此一次</span></div>
            <div class="agenda-side"><strong>21:00</strong><span>35 分钟后</span></div>
          </div>
          <div class="agenda-row tone-green">
            <span class="agenda-icon">${icon('calendar')}</span>
            <div class="agenda-copy"><strong>预约牙医复诊</strong><span>一次性提醒 · 明天</span></div>
            <div class="agenda-side"><strong>10:00</strong><span>明天</span></div>
          </div>
        </div>
      </section>
    </aside>
  </div>`;
}

/* ------------------------------------------------------------------ */
/* 02 — Periodic reminders                                             */
/* ------------------------------------------------------------------ */
const presets = [
  {
    tone: 'orange', icon: 'droplet', title: '喝水提醒', desc: '每 30 分钟 · 喝一杯水',
    on: true, days: ALL, daysNote: '每天',
    segments: ['08:00–11:30', '14:00–17:30', '19:00–21:30'],
    next: '下次 · 今天 20:30', sound: '清泉', message: '该喝水啦，给身体补一点水。',
  },
  {
    tone: 'green', icon: 'eye', title: '护眼休息', desc: '每 20 分钟 · 眺望 20 秒',
    on: true, days: WORKDAYS, daysNote: '工作日',
    segments: ['09:00–12:00', '14:00–18:00', '20:00–22:00'],
    next: '下次 · 周一 09:00', sound: '风铃', message: '看看远处，让眼睛休息 20 秒。',
  },
  {
    tone: 'amber', icon: 'activity', title: '久坐拉伸', desc: '每 60 分钟 · 起来动一动',
    on: false, days: WORKDAYS, daysNote: '工作日',
    segments: ['09:00–12:00', '14:00–18:00'],
    next: '已暂停 · 开启后按计划提醒', sound: '轻敲', message: '起来走一走，伸个懒腰吧。',
  },
  {
    tone: 'blue', icon: 'book', title: '周末慢读', desc: '每 45 分钟 · 读几页书',
    on: true, days: WEEKEND, daysNote: '周末',
    segments: ['10:00–11:30', '20:00–21:30'],
    next: '下次 · 今天 20:45', sound: '书页', message: '翻几页书，把周末还给自己。',
  },
];

function periodicPage() {
  return `
  <header class="page-head">
    <div>
      <div class="eyebrow"><span class="dot"></span><span>周期提醒</span><span class="sep"></span><span class="light">REPEATED</span></div>
      <h1>周期提醒</h1>
      <p class="subtitle">把重复的小事交给此刻：选好星期、时间段与间隔，到点轻轻提醒你。</p>
    </div>
    <div class="head-action"><span class="btn btn-primary">${icon('plus')}新建预设</span></div>
  </header>

  <div class="periodic-grid">
    ${presets.map(p => `
    <section class="card preset-card tone-${p.tone} ${p.on ? '' : 'is-off'}">
      <div class="preset-head">
        <div class="preset-icon">${icon(p.icon)}</div>
        <div class="preset-copy">
          <h3 class="preset-title">${p.title}</h3>
          <p class="preset-desc">${p.desc}</p>
        </div>
        <span class="switch ${p.on ? 'on' : ''}"></span>
      </div>
      <div class="preset-body">
        <div class="preset-row">
          <span class="preset-label">重复星期</span>
          ${days(p.days)}
          <span class="days-note">${p.daysNote}</span>
        </div>
        <div class="preset-row">
          <span class="preset-label">时间段</span>
          <div class="segments">${p.segments.map(s => `<span class="segchip">${s}</span>`).join('')}</div>
        </div>
        <div class="preset-message">${icon('bell')}<span>${p.message}</span></div>
      </div>
      <div class="preset-foot">
        <span class="preset-next ${p.on ? '' : 'is-off'}">${icon(p.on ? 'bell' : 'pause')}${p.next}</span>
        <div class="preset-tools">
          <span class="sound-tag">${icon('volume')}${p.sound}</span>
          <span class="edit-link">编辑 ${icon('chevron-right')}</span>
          <span class="delete-link">${icon('trash')}删除</span>
        </div>
      </div>
    </section>`).join('')}
  </div>`;
}

/* ------------------------------------------------------------------ */
/* 03 — Periodic reminder editor                                       */
/* ------------------------------------------------------------------ */
function segmentRow(start, end) {
  return `
  <div class="segment-edit-row">
    <span class="time">${icon('clock')}${start}</span>
    <span class="dash">—</span>
    <span class="time">${end}</span>
    <span class="seg-trash">${icon('trash')}</span>
  </div>`;
}

function editorPage() {
  return `
  <div class="backline">${icon('chevron-left')}返回周期提醒</div>
  <header class="page-head">
    <div>
      <div class="eyebrow"><span class="dot"></span><span>周期提醒</span><span class="sep"></span><span class="light">编辑预设</span></div>
      <div class="editor-titleline">
        <div class="preset-icon tone-orange">${icon('droplet')}</div>
        <h1>喝水提醒</h1>
      </div>
      <p class="subtitle">把提醒调成你舒服的节奏，保存后立即生效。</p>
    </div>
    <div class="head-action">
      <div class="enable-pill tone-orange">已启用 <span class="switch on"></span></div>
    </div>
  </header>

  <div class="editor-layout tone-orange">
    <section class="card form-card">
      <div class="form-row">
        <span class="form-label">预设名称</span>
        <div class="text-field focus">${icon('edit')}喝水提醒</div>
      </div>
      <div class="form-row">
        <span class="form-label">提醒内容</span>
        <div class="text-field">该喝水啦，给身体补一点水。</div>
      </div>

      <div class="form-divider"></div>

      <div class="weekday-row">
        <span class="form-label">重复星期</span>
        <div class="weekday-picks">${DAY_LABELS.map(d => `<span class="day on">${d}</span>`).join('')}</div>
        <div class="quick-picks">
          <span class="quick-pick">工作日</span>
          <span class="quick-pick">周末</span>
          <span class="quick-pick active">每天</span>
        </div>
      </div>

      <div class="form-divider"></div>

      <div class="form-section-title">
        <h3>提醒时间段</h3>
        <span>每段从开始时刻独立计时，可设置多段</span>
      </div>
      <div class="form-row" style="align-items:flex-start; gap:15px;">
        <span class="form-label" style="padding-top:11px;">时间段<small>每天重复</small></span>
        <div style="flex:1; min-width:0;">
          <div class="segment-edit-list">
            ${segmentRow('08:00', '11:30')}
            ${segmentRow('14:00', '17:30')}
            ${segmentRow('19:00', '21:30')}
          </div>
          <span class="add-seg">${icon('plus')}添加时间段</span>
        </div>
      </div>

      <div class="form-divider"></div>

      <div class="form-row">
        <span class="form-label">提醒间隔</span>
        <div class="interval-row">
          <span class="stepper-btn">${icon('minus')}</span>
          <span class="stepper-value">每 <strong>30</strong> 分钟</span>
          <span class="stepper-btn">${icon('plus')}</span>
          <span class="form-hint">在每个时间段内循环提醒</span>
        </div>
      </div>

      <div class="form-row">
        <span class="form-label">提示音</span>
        <div class="tone-select">
          <span class="circle-play">${icon('play')}</span>
          <span>清泉 · 轻铃声</span>
          ${icon('chevron-down', 'icon-sm')}
        </div>
        <span class="form-hint">点击试听</span>
      </div>

      <div class="form-actions">
        <span class="delete-link editor-delete">${icon('trash')}删除预设</span>
        <div class="form-action-btns">
          <span class="btn btn-soft">取消</span>
          <span class="btn btn-primary">保存修改</span>
        </div>
      </div>
    </section>

    <aside class="card preview-card">
      <span class="preview-kicker">${icon('sparkles')}LIVE PREVIEW · 实时预览</span>
      <h2>下一次提醒</h2>
      <div class="preview-time"><strong>20:30</strong><span>还有 5 分钟</span></div>
      <div class="preview-reminder">
        <span class="mini-drop">${icon('droplet')}</span>
        <div><strong>喝水提醒</strong><span>该喝水啦，给身体补一点水。</span></div>
      </div>
      <div class="preview-rule"></div>
      <div class="preview-subhead">当前时间段<span>19:00–21:30 · 每 30 分钟</span></div>
      <div class="preview-chips">
        <span class="timechip done">19:00</span>
        <span class="timechip done">19:30</span>
        <span class="timechip done">20:00</span>
        <span class="timechip next">20:30</span>
        <span class="timechip">21:00</span>
        <span class="timechip">21:30</span>
      </div>
      <div class="preview-rule second"></div>
      <div class="preview-subhead">今天的时间段<span>3 段 · 共 22 次</span></div>
      <div class="segment-summary">
        <div class="summary-row"><span>08:00–11:30</span><i><b style="width:100%"></b></i><strong>8 次</strong></div>
        <div class="summary-row"><span>14:00–17:30</span><i><b style="width:100%"></b></i><strong>8 次</strong></div>
        <div class="summary-row"><span>19:00–21:30</span><i><b style="width:75%"></b></i><strong>6 次</strong></div>
      </div>
      <div class="preview-note">${icon('info')}<span>结束时刻正好到点也会提醒；<strong>今天还有 3 次</strong>喝水提醒。<br>修改重复星期或时间段后，预览会即时更新。</span></div>
    </aside>
  </div>`;
}

/* ------------------------------------------------------------------ */
/* 04 — One-time reminders                                             */
/* ------------------------------------------------------------------ */
function dateStrip() {
  const cells = [
    ['六', '19', 'today', true], ['日', '20', '', true], ['一', '21', '', false],
    ['二', '22', '', true], ['三', '23', '', false], ['四', '24', '', true], ['五', '25', '', true],
  ];
  return `<div class="date-strip">${cells.map(([wd, d, cls, has]) => `
    <div class="date-cell ${cls}">
      <span>${wd}</span><strong>${d}</strong><i class="${has ? 'has' : ''}"></i>
    </div>`).join('')}</div>`;
}

function onetimePage() {
  return `
  <header class="page-head">
    <div>
      <div class="eyebrow"><span class="dot"></span><span>一次性提醒</span><span class="sep"></span><span class="light">ONE-TIME</span></div>
      <h1>一次性提醒</h1>
      <p class="subtitle">只此一次的重要时刻，提前安放好，到点由此刻提醒你。</p>
    </div>
  </header>

  <div class="once-layout">
    <section class="card once-list-card">
      <div class="section-heading">
        <h2>即将到来</h2>
        <span class="tiny-count"><span class="dot"></span>5 个提醒 · 最近的在今天 21:00</span>
      </div>

      ${dateStrip()}

      <div class="once-feature">
        <div class="once-dateblock">
          <span class="once-today">今天</span>
          <strong>21:00</strong>
          <small>12月19日 · 周六</small>
        </div>
        <div class="once-feature-body">
          <div class="once-feature-tags">
            <span class="tag">${icon('ticket')}一次性提醒</span>
            <span>35 分钟后</span>
          </div>
          <h3>演唱会门票开抢</h3>
          <p>提前打开购票页面，准备好身份证与支付方式。</p>
        </div>
      </div>

      <div class="upcoming-label">接下来</div>
      <div class="once-row tone-green">
        <span class="once-icon">${icon('calendar')}</span>
        <div class="once-copy"><strong>预约牙医复诊</strong><span>12月20日 · 周日 · 仅此一次</span></div>
        <div class="once-when"><strong>10:00</strong><span>明天</span></div>
      </div>
      <div class="once-row tone-blue">
        <span class="once-icon">${icon('cup')}</span>
        <div class="once-copy"><strong>冬至家庭聚餐</strong><span>12月22日 · 周二 · 仅此一次</span></div>
        <div class="once-when"><strong>18:30</strong><span>3 天后</span></div>
      </div>
      <div class="once-row tone-amber">
        <span class="once-icon">${icon('gift')}</span>
        <div class="once-copy"><strong>取预订的蛋糕</strong><span>12月24日 · 周四 · 仅此一次</span></div>
        <div class="once-when"><strong>19:00</strong><span>5 天后</span></div>
      </div>
      <div class="once-row tone-violet">
        <span class="once-icon">${icon('folder')}</span>
        <div class="once-copy"><strong>整理年度照片并备份</strong><span>12月25日 · 周五 · 仅此一次</span></div>
        <div class="once-when"><strong>20:00</strong><span>6 天后</span></div>
      </div>

      <div class="once-history">
        <div class="history-row">
          ${icon('history')}
          <strong>已处理与已错过</strong>
          <span class="history-counts"><span>已处理 2</span><span class="missed">已错过 1</span></span>
          ${icon('chevron-down', 'chev')}
        </div>
      </div>
    </section>

    <section class="card create-card">
      <div class="create-head">
        <h2>新建一次性提醒</h2>
        <span class="plus-tile">${icon('plus')}</span>
      </div>

      <div class="field-label">日期</div>
      <div class="field-box">${icon('calendar')}<span>2026年12月21日</span><span class="field-aux">周一</span></div>
      <div class="field-gap"></div>
      <div class="field-label">时间</div>
      <div class="field-box">${icon('clock')}<span class="num">09:30</span><span class="field-aux">本地时间</span></div>
      <div class="field-gap"></div>
      <div class="field-label">提醒内容</div>
      <div class="field-box">${icon('bell')}<span>预约宽带上门安装</span></div>
      <div class="field-gap"></div>
      <div class="field-label">备注（可选）</div>
      <div class="field-box textarea">${icon('edit')}<span>提前确认周一的到家时间段，准备好身份证。</span></div>

      <div class="once-notice">
        ${icon('info')}
        <span><strong>只提醒这一次。</strong>到期时右下角弹出卡片；如果错过不超过 5 分钟，会补发一次并标记「已错过」。可在设置中关闭补发。</span>
      </div>
      <div class="once-channels">
        <span class="channel-chip">${icon('bell')}右下角卡片</span>
        <span class="channel-chip">${icon('volume')}清泉提示音</span>
        <span class="channel-chip">${icon('shield')}仅存本机</span>
      </div>

      <span class="btn btn-primary">${icon('plus')}添加到提醒</span>
    </section>
  </div>`;
}

/* ------------------------------------------------------------------ */
/* 05 — Settings                                                       */
/* ------------------------------------------------------------------ */
function waveBars(heights) {
  return `<span class="mini-wave">${heights.map(h => `<i style="height:${h}px"></i>`).join('')}</span>`;
}

function settingsPage() {
  return `
  <header class="page-head">
    <div>
      <div class="eyebrow"><span class="dot"></span><span>设置</span><span class="sep"></span><span class="light">PREFERENCES</span></div>
      <h1>设置</h1>
      <p class="subtitle">让提醒更合你的习惯，也把数据留在自己的目录里。</p>
    </div>
  </header>

  <div class="settings-grid">
    <div class="settings-col">
      <section class="card settings-card">
        <div class="settings-title"><span class="title-icon">${icon('sun')}</span>外观与动效</div>
        <div class="setting-row">
          <div class="setting-copy"><strong>主题</strong></div>
          <div class="segmented">
            <span class="seg-option active">${icon('sun')}浅色</span>
            <span class="seg-option">${icon('moon')}深色</span>
            <span class="seg-option">${icon('monitor')}跟随系统</span>
          </div>
        </div>
        <div class="setting-row">
          <div class="setting-copy"><strong>强调色</strong></div>
          <div class="swatches">
            <span class="swatch orange selected">${icon('check')}</span>
            <span class="swatch green"></span>
            <span class="swatch blue"></span>
            <span class="swatch violet"></span>
          </div>
        </div>
        <div class="setting-row">
          <div class="setting-copy"><strong>界面动效</strong><span>卡片回弹、淡入淡出与轻量过渡</span></div>
          <span class="switch on"></span>
        </div>
      </section>

      <section class="card settings-card">
        <div class="settings-title"><span class="title-icon">${icon('calendar')}</span>卡片与提醒</div>
        <div class="setting-row">
          <div class="setting-copy"><strong>显示「昨日未完成」</strong><span>折叠在今日清单顶部，没有时隐藏；关闭后不再展示。</span></div>
          <span class="switch on"></span>
        </div>
        <div class="setting-row">
          <div class="setting-copy"><strong>一次性提醒 · 错过补发</strong><span>错过 5 分钟内会补弹并标记「已错过」；关闭后不再补弹。</span></div>
          <span class="switch on"></span>
        </div>
        <div class="setting-row">
          <div class="setting-copy"><strong>完成任务之后</strong><span>自动离开未完成区域，折叠进底部的「已完成」。</span></div>
          <span class="value-pill good">${icon('check')}自动折叠</span>
        </div>
      </section>

      <section class="card settings-card grow">
        <div class="settings-title"><span class="title-icon">${icon('power')}</span>启动与后台</div>
        <div class="setting-row">
          <div class="setting-copy"><strong>开机自动启动</strong><span>登录 Windows 后自动在托盘后台运行。</span></div>
          <span class="switch"></span>
        </div>
        <div class="setting-row">
          <div class="setting-copy"><strong>点 × 关闭窗口</strong><span>完全退出，结束所有线程并释放内存。</span></div>
          <span class="value-pill">${icon('power')}完全退出</span>
        </div>
        <div class="setting-row">
          <div class="setting-copy"><strong>点 — 最小化</strong><span>隐藏到托盘，定时提醒仍在后台继续。</span></div>
          <span class="value-pill good">${icon('check')}继续提醒</span>
        </div>
      </section>
    </div>

    <div class="settings-col">
      <section class="card settings-card">
        <div class="settings-title"><span class="title-icon">${icon('volume')}</span>提示音</div>
        <div class="setting-row">
          <div class="setting-copy"><strong>界面提示音</strong><span>不同操作使用不同的短音色，提醒卡片更明显。</span></div>
          <span class="switch on"></span>
        </div>
        <div class="volume-line">
          ${icon('volume')}
          <span class="range"><span class="range-fill"></span><span class="range-thumb"></span></span>
          <span class="volume-value">64%</span>
        </div>
        <div class="sound-list">
          <div class="sound-row tone-orange">
            <span class="sound-badge">${icon('bell')}</span>
            <div class="sound-copy"><strong>提醒弹出</strong><span>清泉 · 柔和上升的轻铃声</span></div>
            ${waveBars([3, 7, 12, 18, 10, 15, 7, 4])}
            <span class="play-btn">${icon('play')}</span>
          </div>
          <div class="sound-row tone-green">
            <span class="sound-badge">${icon('sparkles')}</span>
            <div class="sound-copy"><strong>任务操作</strong><span>添加 / 标星 / 完成 / 删除，各有独立短音</span></div>
            ${waveBars([4, 10, 6, 14, 8, 5])}
            <span class="play-btn">${icon('play')}</span>
          </div>
        </div>
        <div class="sound-note">${icon('info')}可随时静音；所有提示音都随程序存放在安装目录，不联网加载。</div>
      </section>

      <section class="card settings-card grow">
        <div class="settings-title"><span class="title-icon">${icon('folder')}</span>数据存储</div>
        <div class="path-box">
          <span class="folder-ic">${icon('folder')}</span>
          <div class="path-copy"><strong>安装目录\\RemindData</strong><span>设置 · 任务 · 提醒记录 · 日志 · 备份</span></div>
          <span class="path-open">打开文件夹</span>
        </div>
        <div class="setting-row">
          <div class="setting-copy"><strong>数据位置</strong><span>不写入 AppData、Temp 或文档目录，也不会在别处新建文件夹。</span></div>
          <span class="value-pill">${icon('shield')}随程序目录</span>
        </div>
        <div class="setting-row">
          <div class="setting-copy"><strong>备份与迁移</strong><span>复制整个安装文件夹，就能带走全部数据。</span></div>
          <span class="value-pill">${icon('folder')}便携</span>
        </div>
        <div class="data-note">
          ${icon('shield')}
          <span><strong>所有产生的文件都在安装目录内。</strong>即使程序装在 C 盘，也只在 C 盘的安装目录里存放，不会另选系统目录。</span>
        </div>
      </section>
    </div>
  </div>`;
}

/* ------------------------------------------------------------------ */
/* 08 — Reminder overview                                              */
/* ------------------------------------------------------------------ */
const overviewPresets = [
  {
    tone: 'orange', icon: 'droplet', title: '喝水提醒', on: true,
    dayLabel: '每天', interval: '每 30 分钟', message: '该喝水啦，给身体补一点水。',
    segments: ['08:00–11:30', '14:00–17:30', '19:00–21:30'],
    nextTime: '20:30', nextSub: '今天 · 5 分钟后',
  },
  {
    tone: 'green', icon: 'eye', title: '护眼休息', on: true,
    dayLabel: '工作日', interval: '每 20 分钟', message: '看看远处，让眼睛休息 20 秒。',
    segments: ['09:00–12:00', '14:00–18:00', '20:00–22:00'],
    nextTime: '09:00', nextSub: '周一 · 工作日',
  },
  {
    tone: 'amber', icon: 'activity', title: '久坐拉伸', on: false,
    dayLabel: '工作日', interval: '每 60 分钟', message: '起来走一走，伸个懒腰吧。',
    segments: ['09:00–12:00', '14:00–18:00'],
    nextTime: '已暂停', nextSub: '开启后按计划提醒',
  },
  {
    tone: 'blue', icon: 'book', title: '周末慢读', on: true,
    dayLabel: '周末', interval: '每 45 分钟', message: '翻几页书，把周末还给自己。',
    segments: ['10:00–11:30', '20:00–21:30'],
    nextTime: '20:45', nextSub: '今天 · 20 分钟后',
  },
];

const overviewOnce = [
  { tone: 'orange', icon: 'ticket', day: '今天', time: '21:00', title: '演唱会门票开抢', sub: '还有 35 分钟', today: true },
  { tone: 'green', icon: 'calendar', day: '明天', time: '10:00', title: '预约牙医复诊', sub: '12月20日 · 周日' },
  { tone: 'blue', icon: 'cup', day: '周二', time: '18:30', title: '冬至家庭聚餐', sub: '12月22日 · 3 天后' },
  { tone: 'amber', icon: 'gift', day: '周四', time: '19:00', title: '取预订的蛋糕', sub: '12月24日 · 5 天后' },
  { tone: 'violet', icon: 'folder', day: '周五', time: '20:00', title: '整理年度照片并备份', sub: '12月25日 · 6 天后' },
];

function overviewPage() {
  return `
  <header class="page-head ov-head">
    <div>
      <div class="eyebrow"><span class="dot"></span><span>提醒总览</span><span class="sep"></span><span class="light">ALL REMINDERS</span></div>
      <h1>提醒总览</h1>
      <p class="subtitle">一共 <strong>9 个提醒</strong>：4 个周期预设，5 个一次性提醒。点开任意一条，就能查看或编辑详情。</p>
    </div>
    <div class="head-action"><span class="btn btn-primary">${icon('plus')}新建提醒${icon('chevron-down', 'icon-sm')}</span></div>
  </header>

  <div class="ov-layout">
    <section class="card ov-periodic-card">
      <div class="ov-card-head">
        <div class="ov-card-title">
          <span class="ov-sec-icon tone-orange">${icon('repeat')}</span>
          <h2>周期预设</h2>
          <span class="ov-count">4</span>
        </div>
        <div class="ov-filter">
          <span class="active">全部 4</span>
          <span>运行中 3</span>
          <span>已暂停 1</span>
        </div>
      </div>

      <div class="ov-preset-list">
        ${overviewPresets.map(p => `
        <div class="ov-preset-row tone-${p.tone} ${p.on ? '' : 'is-off'}">
          <div class="ov-preset-icon">${icon(p.icon)}</div>
          <div class="ov-preset-main">
            <div class="ov-preset-titleline">
              <strong>${p.title}</strong>
              <span class="ov-meta-pill">${p.dayLabel}</span>
              <span class="ov-meta-pill interval">${p.interval}</span>
            </div>
            <p class="ov-preset-message">${p.message}</p>
            <div class="ov-preset-times">${p.segments.map(s => `<span>${s}</span>`).join('')}</div>
          </div>
          <div class="ov-preset-next">
            <span class="ov-next-label">${p.on ? '下一次' : '状态'}</span>
            <strong class="${p.on ? '' : 'paused'}">${p.nextTime}</strong>
            <span class="ov-next-sub">${p.nextSub}</span>
          </div>
          <div class="ov-preset-tail">
            <span class="switch ${p.on ? 'on' : ''}"></span>
            ${icon('chevron-right', 'ov-row-chev')}
          </div>
        </div>`).join('')}
      </div>

      <div class="ov-periodic-foot">
        <span class="ov-add-link">${icon('plus')}新建周期预设</span>
        <span class="ov-hint">${icon('edit')}点击任意预设，查看或编辑详情</span>
      </div>
    </section>

    <aside class="ov-side">
      <section class="ov-highlight">
        <div class="ov-hl-top">
          <span class="ov-hl-label"><i></i>下一次提醒</span>
          <span class="ov-hl-eta">还有 5 分钟</span>
        </div>
        <div class="ov-hl-main">
          <div class="ov-hl-icon">${icon('droplet')}</div>
          <div class="ov-hl-copy">
            <h3>喝水提醒</h3>
            <p>每天 · 每 30 分钟 · 19:00–21:30</p>
          </div>
          <div class="ov-hl-time"><strong>20:30</strong><span>今天</span></div>
        </div>
      </section>

      <section class="card ov-once-card">
        <div class="ov-card-head">
          <div class="ov-card-title">
            <span class="ov-sec-icon tone-blue">${icon('calendar')}</span>
            <h2>一次性提醒</h2>
            <span class="ov-count">5</span>
          </div>
          <span class="ov-history-link">已处理 2 · 已错过 1 ${icon('chevron-right')}</span>
        </div>
        <div class="ov-once-list">
          ${overviewOnce.map(o => `
          <div class="ov-once-row tone-${o.tone} ${o.today ? 'is-today' : ''}">
            <div class="ov-once-icon">${icon(o.icon)}</div>
            <div class="ov-once-when"><span>${o.day}</span><strong>${o.time}</strong></div>
            <div class="ov-once-copy"><strong>${o.title}</strong><span>${o.sub}</span></div>
            ${icon('chevron-right', 'ov-once-chev')}
          </div>`).join('')}
        </div>
      </section>
    </aside>
  </div>`;
}

function deletePresetModal() {
  return `
  <div class="modal-layer">
    <div class="modal-card">
      <span class="modal-x">${icon('x')}</span>
      <div class="modal-icon">${icon('trash')}</div>
      <h2>删除「喝水提醒」？</h2>
      <p class="modal-desc">删除后，这个预设将不再提醒。它的星期、时间段、间隔、提醒文案，以及尚未触发的稍后提醒都会被移除。</p>
      <div class="modal-summary tone-orange">
        <span class="modal-preset-icon">${icon('droplet')}</span>
        <div><strong>喝水提醒</strong><span>每天 · 每 30 分钟 · 3 个时间段</span></div>
        <span class="modal-next">下一次 20:30</span>
      </div>
      <div class="modal-warning">${icon('info')}此操作无法撤销；「今日清单」里的任务和其他预设不受影响。</div>
      <div class="modal-actions">
        <span class="btn btn-soft">取消</span>
        <span class="btn btn-danger">${icon('trash')}删除预设</span>
      </div>
    </div>
  </div>`;
}

/* ------------------------------------------------------------------ */
/* 06 — Desktop popup                                                  */
/* ------------------------------------------------------------------ */
const desktopPopup = `<!doctype html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=1600, initial-scale=1">
  <title>此刻 · 桌面提醒卡片</title>
  <link rel="stylesheet" href="../src/styles.css">
</head>
<body>
  <div class="desktop">
    <div class="desk-caption">
      <span class="cap-no">NO.06 · 桌面提醒</span>
      <h2>右下角提醒卡片</h2>
      <p>多条提醒同时到点时依次排列，不遮挡任务栏；按钮点击后会有轻量动效与提示音。</p>
    </div>
    <div class="wallpaper-mark"><strong>21:00</strong><span>此刻<br>准时被轻轻想起</span></div>

    <div class="popup-stack">
      <div class="popup">
        <div class="popup-head">
          <div class="popup-icon">${icon('droplet')}</div>
          <div class="popup-head-copy">
            <div class="popup-kicker"><span class="accent">周期提醒</span><span class="sep"></span><span>每天 · 每 30 分钟</span></div>
            <div class="popup-title">喝水提醒</div>
          </div>
          <div class="popup-when">${icon('clock')}21:00</div>
          <div class="popup-close">${icon('x')}</div>
        </div>
        <div class="popup-message">该喝水啦，给身体补一点水。</div>
        <div class="popup-sub">上一次在 20:30 · 下一次将在 21:30</div>
        <div class="popup-actions">
          <div class="popup-btn primary">知道了</div>
          <div class="popup-btn secondary">${icon('clock')}稍后 10 分钟</div>
        </div>
      </div>

      <div class="popup">
        <div class="popup-head">
          <div class="popup-icon urgent">${icon('ticket')}</div>
          <div class="popup-head-copy">
            <div class="popup-kicker"><span class="accent">一次性提醒</span><span class="sep"></span><span>只提醒这一次</span></div>
            <div class="popup-title">演唱会门票开抢</div>
          </div>
          <div class="popup-when">${icon('clock')}21:00</div>
          <div class="popup-close">${icon('x')}</div>
        </div>
        <div class="popup-message"><span class="now-tag">就是现在</span>开抢！提前打开购票页面</div>
        <div class="popup-sub">准备好身份证和支付方式，祝你好运。</div>
        <div class="popup-actions">
          <div class="popup-btn primary orange">已处理</div>
          <div class="popup-btn secondary">${icon('clock')}稍后 5 分钟</div>
        </div>
      </div>
    </div>

    <div class="taskbar">
      <div class="tb-center">
        <span class="tb-app win">${icon('grid')}</span>
        <span class="tb-app">${icon('search')}</span>
        <span class="tb-folder">${icon('folder')}</span>
        <span class="tb-browser"></span>
        <span class="tb-app">${icon('cup')}</span>
        <span class="tb-app moment">${icon('brand')}</span>
      </div>
      <div class="tray">
        <span class="soft-dot"></span>
        <span class="tray-moment">${icon('brand')}</span>
        ${icon('wifi')}
        ${icon('volume')}
        ${icon('battery')}
        <div class="tray-clock"><strong>21:00</strong><span>2026/12/19</span></div>
      </div>
    </div>
  </div>
</body>
</html>`;

/* ------------------------------------------------------------------ */
/* Write everything                                                    */
/* ------------------------------------------------------------------ */
const pages = [
  { name: '01-today-light', html: page({ no: '01', active: 'today', label: '今日首页 · 亮色', body: todayPage() }) },
  { name: '02-recurring-reminders', html: page({ no: '02', active: 'periodic', label: '周期提醒 · 预设卡片视图', body: periodicPage() }) },
  { name: '03-reminder-editor', html: page({ no: '03', active: 'periodic', label: '周期提醒 · 编辑预设', body: editorPage() }) },
  { name: '04-one-time-reminders', html: page({ no: '04', active: 'onetime', label: '一次性提醒 · 列表与新建', body: onetimePage() }) },
  { name: '05-settings', html: page({ no: '05', active: 'settings', label: '设置 · 偏好、声音与数据', body: settingsPage() }) },
  { name: '06-reminder-popups', html: desktopPopup },
  { name: '07-today-dark', html: page({ no: '07', theme: 'dark', active: 'today', label: '今日首页 · 深色备选', body: todayPage(), right: '深色为备选方向 · 最终是否提供双主题可再确认' }) },
  { name: '08-reminder-overview', html: page({ no: '08', active: 'overview', label: '提醒总览 · 全部预设与一次性提醒', body: overviewPage() }) },
  { name: '09-delete-preset', html: page({ no: '09', active: 'periodic', label: '周期提醒 · 删除预设确认', body: periodicPage(), overlay: deletePresetModal() }) },
];

for (const p of pages) {
  fs.writeFileSync(path.join(htmlDir, `${p.name}.html`), p.html, 'utf8');
  console.log(`html/${p.name}.html`);
}
