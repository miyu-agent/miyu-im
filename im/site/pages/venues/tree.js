// 频道树（施工 I-323，2026-12-08 项目主人真机验收：照 Discord 左栏的样子）：一个服务器的频道照宿主交的先后（Discord 里的先后）
// 分成几段，不在分类里的在最前面、没有标题；一个分类一段，标题一行（名字后面一个箭头），点了收起、展开；频道一行是「# 名字」。
// 新建会话（create.js）、服务器卡的「频道」页（channels.js）都用它。
import { element, icon } from '../../shell/i18n.js';
import { channelName } from './names.js';

/** 把一个服务器的频道（[{ section, … }]，照先后）分成几段：[{ name（分类的名字，不在分类里的是 null）, channels }]。 */
export function sections(channels) {
  const parts = [];
  for (const channel of channels) {
    const name = channel.section || null;
    const last = parts[parts.length - 1];
    if (last && last.name === name) last.channels.push(channel);
    else parts.push({ name, channels: [channel] });
  }
  return parts;
}

/** 一段：`name` 是分类的名字（没有的不画标题、不能收起），`rows` 是它的几行。`closed` 是收起着的几段的记号（Set），`key` 是这一段
 *  的记号：点标题改它，重画时照它；`forced` 的（正在搜）都展开着。 */
export function sectionBlock(name, rows, { closed, key, forced = false } = {}) {
  const box = element('div', 'ch-section');
  const body = element('div', 'ch-body');
  body.append(...rows);
  if (!name) {
    box.append(body);
    return box;
  }
  const head = element('button', 'ch-head');
  head.type = 'button';
  const set = (open) => {
    body.hidden = !open;
    head.setAttribute('aria-expanded', String(open));
    head.replaceChildren(element('span', null, name), icon(open ? 'i-down' : 'i-right'));
  };
  head.addEventListener('click', () => {
    const open = body.hidden;
    if (closed && key) {
      if (open) closed.delete(key);
      else closed.add(key);
    }
    set(open);
  });
  set(forced || !(closed && key && closed.has(key)));
  box.append(head, body);
  return box;
}

/** 频道那一行左边的「# 名字」：`name` 是宿主交的「服务器名 #频道名」。 */
export function channelLabel(name) {
  const label = element('div', 'ch-name grow');
  label.append(element('span', 'ch-hash', '#'), element('span', 'ch-text', channelName(name).replace(/^#/, '')));
  return label;
}
