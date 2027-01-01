// 首页（设计 01 第八节第 2 条，施工 I-6 上起）：一个连接都没有的正中一个「新建连接」；有连接的「连接」一栏，一个机器人一张卡：
// 头像（页面服务转的，取不到的写平台的字母）、平台的角标、名字（没问到的写号）、平台和实现、号和连了多久；断开了的卡留着，写断开
// 多久、在重连（施工 I-6 中）。齿轮打开连接设置，「新建连接」打开引导。下面是「今天」四个数（I-100：统计拆回侧栏「数据统计」，首页只留这几个，today.js）、插件的首页
// 卡片（施工 I-8 下，plugin-cards.js）和最近的运行日志（只读，能按级别筛），宿主推了变了跟着连接一起再问（施工 I-6 下）。「今天」下面一块
// 「会话设置」（施工 I-222，todolist 第 35 条：有人一开始找不到在哪设会话）：名单里几个群、几个私聊，点了去会话设置页；名单是空的写「还没有
// 会话」、去添加。连了多久
// 每分钟照本机的钟重画一次（不问宿主）。
// 连接不止一个时连接那一排就是切换器（施工 I-85 中，设计 07 第二节第 2 条）：前面一张「全部」，点一张选中它（shell/connection.js），
// 选中的底色深一档；齿轮照旧开那个连接的设置（问、存都带它的平台）。「今天」、日志跟着选中的连接问（施工 I-85 下）。
// 连接表（施工 I-81 下中，设计 07 第 7.7 节：一个连接一个端口、一个 Token）：照宿主的 status 的 connections 读；设了 Token、还没有号
// 从它的端口连进来过的，排在机器人的卡后面一张「等 NapCat 连上」，写端口；机器人的卡、这张卡的齿轮都改它那个端口的连接。
import { element, icon, say } from '../../shell/i18n.js';
import { picture } from '../../shell/avatar.js';
import { mark, platform } from './platforms.js';
import { openSettings } from './settings.js';
import { pluginCards } from './plugin-cards.js';
import { activityRows, namesOf } from './activity.js';
import { todayPanel } from './today.js';
import { chooseConnection, chosenOf, EVERY, goTo, onConnection } from '../../shell/connection.js';
import { openWizard } from './wizard.js';
import { entries } from '../venues/model.js';
import { connectionSignature } from './connection-signature.js';

/** 在 `view` 里起首页：`request` 调宿主的方法。交回 update(connections)、dispose()。 */
export function mountHome(view, { request }) {
  let connections = [];
  // 连接表：宿主 status 的 connections（地址、端口、有没有 Token）、平台、NapCat 那边的路径。
  let table = { entries: [], platform: null, path: '/ws' };
  let wizard = null;
  let logs = [];
  let level = 'all';
  let names = new Map();
  let drawnConnections = '';
  // 名单里的群、私聊各几个（施工 I-222）；还没问到的是空的，不画那一块。
  let listed = null;
  // 日志看活动还是原始的（施工 I-19）：记在这台浏览器上。
  let mode = 'activity';
  try {
    if (localStorage.getItem('miyu-im-log-mode') === 'raw') mode = 'raw';
  } catch {
    // 记不住就算了。
  }
  const plugins = pluginCards(request);
  const today = todayPanel(request);
  const refresh = async () => {
    const picked = chosenOf(connections);
    try {
      const wanted = mode === 'activity' ? { level: 'all', limit: 120 } : { level, limit: 30 };
      if (picked) wanted.connection = picked.id;
      let cards;
      let status;
      [logs, cards, status] = await Promise.all([
        request('logs', wanted).then((answer) => answer.logs),
        request('cards.get').catch(() => null),
        request('status').catch(() => null),
      ]);
      if (status) table = { entries: status.connections || [], platform: status.platform, path: status.path || '/ws' };
      names = namesOf(cards);
      if (cards) {
        // 照会话页同一个算法数（`venues/model.js`）：群聊名单里的群、私聊白名单里的人。
        const all = entries(cards);
        listed = {
          groups: all.filter((one) => one.kind === 'group').length,
          privates: all.filter((one) => one.kind === 'private').length,
        };
      }
    } catch {
      return;
    }
    today.update(picked);
    draw();
  };
  const newButton = (className) => {
    const button = element('button', className);
    button.append(icon('i-plus'), document.createTextNode(say('home/new')));
    button.addEventListener('click', () => {
      wizard = openWizard(request, table);
      wizard.update(connections);
    });
    return button;
  };
  const draw = () => {
    const waiting = waitingOf(table, connections);
    if (connections.length === 0 && waiting.length === 0) {
      const box = element('div', 'empty');
      const inner = element('div');
      inner.append(
        element('h2', null, say('home/empty-title')),
        element('p', null, say('home/empty-text')),
        newButton('btn primary lg'),
      );
      box.append(inner);
      view.replaceChildren(box);
      return;
    }
    const head = element('div', 'view-head');
    head.append(element('h1', null, say('nav/home')));
    const section = element('div', 'section-head');
    section.append(
      element('h2', null, say('home/connections')),
      element('span', 'faint', say('home/count', { count: connections.length })),
      element('span', 'grow'),
      newButton('btn primary'),
    );
    const grid = element('div', 'conn-grid');
    const picking = connections.length > 1;
    const picked = chosenOf(connections);
    if (picking) grid.append(everyTile(connections, picked === null));
    for (const one of connections) {
      grid.append(tile(one, { request, table }, picking ? { on: picked?.id === one.id } : null));
    }
    for (const entry of waiting) grid.append(waitingTile(entry, { request, table }));
    const choose = (chosen) => {
      if (chosen === 'activity' || chosen === 'raw') {
        mode = chosen;
        try {
          localStorage.setItem('miyu-im-log-mode', chosen);
        } catch {
          // 记不住就算了。
        }
      } else {
        level = chosen;
      }
      refresh();
    };
    const tagged = !picked && picking;
    const parts = [head, section, grid, today.head, today.body];
    if (listed) parts.push(venuesPanel(listed));
    view.replaceChildren(...parts, plugins.box, logPanel(logs, { level, mode, names, tagged }, choose));
  };
  const timer = setInterval(draw, 60000);
  const unlisten = onConnection(() => {
    draw();
    refresh();
  });
  draw();
  return {
    update(now) {
      const signature = connectionSignature(now);
      connections = now;
      wizard?.update(now);
      if (signature === drawnConnections) return;
      drawnConnections = signature;
      draw();
      refresh();
    },
    dispose() {
      clearInterval(timer);
      unlisten();
      today.dispose();
    },
  };
}

/** 「会话设置」那一块（施工 I-222）：名单里有的写几个群、几个私聊，「去设置」；空的写名单里还没有（施工 I-272：原来写「还没有会话」，
 *  私聊照默认值聊着也这么写，对不上），「＋ 添加会话」。都跳会话设置页。 */
function venuesPanel({ groups, privates }) {
  const panel = element('div', 'panel home-venues');
  const none = groups + privates === 0;
  const words = element('div', 'grow');
  words.append(element('b', null, say('nav/venues')));
  words.append(element('span', 'faint', none ? say('home/venues-none') : say('home/venues-count', { groups, privates })));
  const go = element('button', none ? 'btn primary' : 'btn');
  if (none) go.append(icon('i-plus'));
  go.append(document.createTextNode(say(none ? 'home/venues-add' : 'home/venues-go')));
  go.addEventListener('click', () => goTo('venues'));
  panel.append(words, go);
  return panel;
}

/** 最近的运行日志：头上切「活动」「原始日志」（施工 I-19）；原始的再按级别筛（全部、提醒、出错），一行一条，新的在前。 */
function logPanel(logs, { level, mode, names, tagged }, choose) {
  const panel = element('div', 'panel logs');
  const head = element('h3', null, say('home/logs'));
  const modes = element('span', 'log-filter');
  for (const [value, label] of [['activity', say('logs/activity')], ['raw', say('logs/raw')]]) {
    const button = element('button', value === mode ? 'on' : null, label);
    button.addEventListener('click', () => choose(value));
    modes.append(button);
  }
  head.append(modes);
  if (mode === 'raw') {
    const filter = element('span', 'log-filter');
    for (const [value, label] of [['all', say('logs/all')], ['warn', say('logs/warn')], ['error', say('logs/error')]]) {
      const button = element('button', value === level ? 'on' : null, label);
      button.addEventListener('click', () => choose(value));
      filter.append(button);
    }
    head.append(filter);
  }
  panel.append(head);
  if (mode === 'activity') {
    const rows = activityRows(logs, names, tagged);
    if (rows.length === 0) panel.append(element('p', 'faint', say('logs/none')));
    panel.append(...rows);
    return panel;
  }
  if (logs.length === 0) panel.append(element('p', 'faint', say('logs/none')));
  for (const line of logs) {
    const row = element('div', 'log');
    const time = element('span', 'faint', line.time);
    time.title = line.date;
    row.append(time, element('span', `lv lv-${line.level.toLowerCase()}`, line.level), logText(line.text));
    row.title = line.text;
    panel.append(row);
  }
  return panel;
}

/** 日志的一行字照核心的写法拆开上色（施工 I-6 补三，2026-10-20 项目主人定）：「这件事」正常色，后面的 `键=` 淡一档，值正常色。
 *  值里有空白、引号的核心加了双引号，照原样画。 */
function logText(text) {
  const shown = element('span', 'log-text');
  const at = text.search(/ [a-z_][a-z0-9_.]*=/);
  shown.append(element('span', 'log-msg', at < 0 ? text : text.slice(0, at)));
  if (at < 0) return shown;
  for (const field of text.slice(at).matchAll(/\s*([a-z_][a-z0-9_.]*)=("(?:[^"\\]|\\.)*"|\S+)/g)) {
    shown.append(document.createTextNode(' '), element('span', 'log-key', `${field[1]}=`), element('span', 'log-value', field[2]));
  }
  return shown;
}

/** 切换器头上的「全部」：几个连接、几个连着（施工 I-85 中）。 */
function everyTile(connections, on) {
  const card = element('div', on ? 'conn-tile pick on' : 'conn-tile pick');
  const face = element('span', 'avatar every');
  face.append(icon('i-link'));
  const grow = element('div', 'grow');
  const connected = connections.filter((one) => one.connected).length;
  grow.append(
    element('b', null, say('conn/all')),
    element('div', 'soft', say('conn/all-line', { count: connections.length, connected })),
  );
  card.append(face, grow);
  card.addEventListener('click', () => chooseConnection(EVERY));
  return card;
}

/** 连接表里设了 Token、还没有号从它的端口连进来过的那几个（连着的、断开了的号都带它的端口）。 */
function waitingOf(table, connections) {
  const used = new Set(connections.filter((one) => one.platform === table.platform).map((one) => one.listen));
  return table.entries.filter((entry) => entry.token === 'set' && !used.has(entry.listen));
}

/** 连接 `one`（机器人）在连接表里的那一项：照它进来的端口找；不知道它从哪个端口进来的、表里又只有一项的就是那一项。找不到的
 *  是空的（齿轮照旧改原来的那几项）。 */
function entryOf(one, table) {
  if (one.platform !== table.platform) return null;
  if (one.listen === undefined) return table.entries.length === 1 ? table.entries[0] : null;
  return table.entries.find((entry) => entry.listen === one.listen) || null;
}

/** 开连接 `one`（机器人，没有的是还没连上的）、连接表里那一项 `entry` 的设置：问、存都带平台。 */
function settingsOf(one, entry, { request, table }) {
  const on = one?.platform || table.platform;
  openSettings((method, params) => request(method, { ...params, platform: on }), one, { entry, count: table.entries.length });
}

/** 「等 NapCat 连上」：连接表里还没有号连进来过的一个连接，写端口；齿轮改它。 */
function waitingTile(entry, context) {
  const shown = platform(context.table.platform);
  const card = element('div', 'conn-tile off');
  const face = element('span', `avatar pf-face pf-${context.table.platform}`);
  face.append(mark(shown));
  const grow = element('div', 'grow');
  const state = element('div', 'faint');
  state.append(element('span', 'dot off'), document.createTextNode(` ${say('conn/waiting-line', { port: entry.listen })}`));
  grow.append(element('b', null, say('conn/waiting')), element('div', 'soft', shown.name()), state);
  const gear = element('button', 'icon-button');
  gear.title = say('settings/open');
  gear.append(icon('i-gear'));
  gear.addEventListener('click', () => settingsOf(null, entry, context));
  card.append(face, grow, gear);
  return card;
}

/** 一个连接的卡：`picking` 不空的是切换器上的一张（`on` 是选中着），点了选中它。 */
function tile(one, context, picking) {
  const shown = platform(one.platform);
  let className = one.connected ? 'conn-tile' : 'conn-tile off';
  if (picking) className += picking.on ? ' pick on' : ' pick';
  const card = element('div', className);
  const bot = element('span', 'bot');
  const face = element('span', `avatar pf-face pf-${one.platform}`);
  face.append(mark(shown));
  if (one.avatar) picture(face, one.avatar, () => (face.className = 'avatar'));
  const badge = element('span', `pf-badge pf-${one.platform}`);
  badge.append(mark(shown));
  bot.append(face, badge);
  const grow = element('div', 'grow');
  let line = shown.name();
  if (shown.line?.(one)) line = shown.line(one);
  else if (one.implementation) line = say('conn/line', { platform: shown.name(), implementation: one.implementation, version: one.version });
  else if (one.username) line = say('conn/line-username', { platform: shown.name(), username: one.username });
  const state = element('div', 'faint');
  // 驱动报的毛病（Telegram，施工 I-181）：别处也在收（409）、令牌失效（401）写在状态那一行；隐私模式开着的另起一行提醒。
  // 没连上过的（令牌一开始就失效、代理不对、连不上）没有号、没有连上的时刻，照毛病说。
  // 平台自己有话说的（Discord：令牌、Gateway、网络）照它的。
  const said = ['elsewhere', 'token', 'network', 'proxy', 'no_token', 'gateway'];
  const trouble = said.includes(one.trouble) && (one.trouble !== 'network' || !one.since) ? one.trouble : null;
  const stateText = trouble ? say(shown.troubles?.[trouble] || `conn/${trouble}`, { bot: one.bot || '—' }) : since(one);
  state.append(element('span', one.connected && !trouble ? 'dot on' : 'dot off'), document.createTextNode(` ${stateText}`));
  grow.append(element('b', null, one.name || one.bot || say('conn/unnamed')), element('div', 'soft', line), state);
  const warning = shown.warn ? shown.warn(one) : one.trouble === 'privacy' ? 'conn/privacy' : null;
  if (warning) {
    const warn = element('div', 'conn-warn');
    warn.append(icon('i-eye-off'), document.createTextNode(say(warning)));
    grow.append(warn);
  }
  const gear = element('button', 'icon-button');
  gear.title = say('settings/open');
  gear.append(icon('i-gear'));
  gear.addEventListener('click', (event) => {
    event.stopPropagation();
    // 连接设置照这个连接的平台问、存（施工 I-85 中），改连接表里它进来的那个端口的一项（施工 I-81 下中）。
    settingsOf(one, entryOf(one, context.table), context);
  });
  card.append(bot, grow, gear);
  if (picking) card.addEventListener('click', () => chooseConnection(one.id));
  return card;
}

/** 「号 · 已连多久」，断开了的「号 · 断开多久，在重连」。 */
function since(one) {
  const minutes = Math.floor((Date.now() - one.since) / 60000);
  const hours = Math.floor(minutes / 60);
  const fields = { bot: one.bot, n: minutes };
  if (!one.connected) {
    if (minutes < 1) return say('conn/gone-now', fields);
    if (minutes < 60) return say('conn/gone-minutes', fields);
    if (hours < 24) return say('conn/gone-hours', { ...fields, n: hours });
    return say('conn/gone-days', { ...fields, n: Math.floor(hours / 24) });
  }
  if (minutes < 1) return say('conn/since-now', fields);
  if (minutes < 60) return say('conn/since-minutes', fields);
  if (hours < 24) return say('conn/since-hours', { ...fields, n: hours });
  return say('conn/since-days', { ...fields, n: Math.floor(hours / 24) });
}
