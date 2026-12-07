// 新建会话（施工 I-7 上，设计 01 第八节第 3 条；I-7 上修照平台）：在这个平台上新建，有哪几种会话、号怎么叫、怎么找由平台给
// （platforms.js 的 venues）：只有一种的不用先选。先选群聊还是私聊，再一个搜索框：搜 AI 在的群、联系人，搜到了就用（带头像）；搜不到、
// 填的是号码的照号直接新建（QQ 的私聊白名单要先加，对方加 AI 好友时才自动通过，所以不能只从好友里选）；不是号码的写「没搜到」。已经
// 在名单里的不列。「添加并设置」交 cards.add（私聊的写 p:<号>），加好了关掉、交回号，会话页接着打开它的浮窗。
import { element, icon, say, spaced } from '../../shell/i18n.js';
import { openDialog, toast } from '../../shell/dialog.js';
import { venueKinds } from '../home/platforms.js';
import { face } from './face.js';
import { channelLabel, sectionBlock, sections } from './tree.js';
import { searchBox } from '../../shell/search.js';

/** 号码的样子。 */
const NUMBER = /^\d{1,20}$/;

/** 最多列几个。 */
const SHOWN = 50;

/** 开新建；`context` 是 { request, platform, answer（cards.get 的回答）, listed（已经在名单里的 group:<号>、private:<号>） }，加好了
 *  调 `onAdded(type, id)`。 */
export function openCreate(context, onAdded) {
  const kinds = venueKinds(context.platform);
  const types = Object.keys(kinds);
  const dialog = openDialog(say('create/title'));
  const back = element('button', 'icon-button');
  back.title = say('wizard/back');
  back.append(icon('i-left'));
  back.addEventListener('click', () => pick());
  dialog.head.prepend(back);

  const pick = () => {
    back.hidden = true;
    dialog.setTitle(say('create/title'));
    dialog.foot.hidden = true;
    const grid = element('div', 'kinds');
    for (const type of types) {
      const button = element('button', 'kind');
      const mark = element('span', 'ico');
      mark.append(icon(type === 'group' ? 'i-users' : 'i-user'));
      const hint = spaced(say(`create/${type}-hint`, { id: kinds[type].id() }));
      button.append(mark, element('b', null, say(`create/${type}`)), element('small', null, hint));
      button.addEventListener('click', () => search(type));
      grid.append(button);
    }
    dialog.body.replaceChildren(grid);
  };

  const search = (type) => {
    back.hidden = types.length < 2;
    dialog.setTitle(say(`create/${type}-title`));
    const word = kinds[type].id();
    const input = searchBox(spaced(say('create/search', { id: word })), 'wide-input');
    const list = element('div', 'pick-list');
    const known = (type === 'group' ? context.answer.groups : context.answer.friends) || [];
    let picked = null;
    // 收起着的几个分类（频道树，施工 I-323）：重画时照旧。
    const closed = new Set();
    const add = element('button', 'btn primary', say('create/add'));
    // 搜到的一项是宿主认得的（Discord 照它有没有 within 分服务器、频道）。
    const line = (one) => {
      const named = `${kinds[type].id({ ...one, known: true })} ${one.id}`;
      return [named, ...(one.members ? [say('venues/members', { count: one.members })] : [])].join(' · ');
    };
    const draw = () => {
      const typed = input.value.trim();
      const lower = typed.toLowerCase();
      const matches = (one) => !typed || String(one.id).includes(typed) || String(one.name || '').toLowerCase().includes(lower);
      const has = (one) => context.listed.has(`${type}:${one.id}`);
      // 有上一层的（Discord，施工 I-323）照平台左栏的样子画成一棵树：服务器一行（已经在名单里的照样画出来、不能选），下面是它的
      // 频道，一个分类一段、点标题收起展开，频道一行是「# 名字」；已经另设了卡的频道写「已另设」、不能选。正在搜的只留搜到的、都展开。
      const servers = known.filter((one) => one.within == null && known.some((other) => String(other.within) === String(one.id)));
      const inTree = new Set(servers.flatMap((server) => [String(server.id), ...known.filter((one) => String(one.within) === String(server.id)).map((one) => String(one.id))]));
      const hits = known.filter((one) => !inTree.has(String(one.id)) && !has(one) && matches(one)).slice(0, SHOWN);
      const rows = hits.map((one) => row(String(one.id), one.name || String(one.id), line(one)));
      const nodes = [...rows];
      for (const server of servers) {
        const under = known.filter((one) => String(one.within) === String(server.id) && (matches(one) || matches(server)));
        if (under.length === 0 && !matches(server)) continue;
        const head = row(String(server.id), server.name || String(server.id), has(server) ? say('create/listed') : line(server), false, has(server) ? 'still' : '');
        if (!has(server)) rows.push(head);
        nodes.push(head);
        for (const part of sections(under)) {
          const made = part.channels.map((one) => {
            const one_row = channelRow(String(one.id), one.name || String(one.id), has(one));
            if (!has(one)) rows.push(one_row);
            return one_row;
          });
          nodes.push(sectionBlock(part.name, made, { closed, key: `${server.id}/${part.name}`, forced: Boolean(typed) }));
        }
      }
      const exact = hits.some((one) => String(one.id) === typed);
      const listed = NUMBER.test(typed) && context.listed.has(`${type}:${typed}`);
      if (NUMBER.test(typed) && !exact && !listed) {
        rows.unshift(row(typed, say('create/new-row', { id: word, number: typed }), kinds[type].newHint(), true));
        nodes.unshift(rows[0]);
      }
      if (listed) list.replaceChildren(element('p', 'faint pick-none', say('create/listed')), ...nodes);
      else if (typed && rows.length === 0) list.replaceChildren(element('p', 'faint pick-none', say('create/none')));
      else list.replaceChildren(...nodes);
      choose(rows[0] || null);
    };
    const choose = (chosen) => {
      picked = chosen;
      for (const one of list.querySelectorAll('.pick')) one.classList.toggle('on', one === chosen);
      // 选中的那一行在收起着的分类里的（头一行默认选中时）不算选了：先展开才看得见。
      add.disabled = !chosen;
    };
    // 频道树里的一行：「# 名字」；`own` 的（已经另设了卡）写「已另设」、不能选。
    const channelRow = (id, name, own) => {
      const one = element('div', own ? 'pick sub still' : 'pick sub');
      one.dataset.id = id;
      one.title = `${kinds[type].id({ within: true })} ${id}`;
      one.append(channelLabel(name));
      if (own) {
        one.append(element('span', 'faint ch-own', say('venue/channel-own')));
        return one;
      }
      one.addEventListener('click', () => choose(one));
      one.addEventListener('dblclick', () => submit());
      return one;
    };
    const row = (id, name, text, fresh = false, kind = '') => {
      const one = element('div', kind ? `pick ${kind}` : 'pick');
      one.dataset.id = id;
      let round;
      if (fresh) {
        round = element('span', `avatar hx${type === 'group' ? ' sq' : ''}`);
        round.append(icon('i-plus'));
      } else {
        round = face(type, id, name, context.platform);
      }
      const named = element('div', 'grow', name);
      named.append(element('small', null, text));
      one.append(round, named);
      if (kind === 'still') return one;
      one.addEventListener('click', () => choose(one));
      one.addEventListener('dblclick', () => submit());
      return one;
    };
    const submit = async () => {
      if (!picked || add.disabled) return;
      add.disabled = true;
      const id = picked.dataset.id;
      try {
        const answer = await context.request('cards.add', { value: type === 'group' ? id : `p:${id}` });
        if (answer.id) {
          dialog.close();
          onAdded(type, String(answer.id));
          return;
        }
        toast(answer.message || say('failed/save'));
      } catch {
        toast(say('failed/save'));
      }
      add.disabled = false;
    };
    input.addEventListener('input', draw);
    input.addEventListener('keydown', (event) => {
      if (event.key === 'Enter') submit();
    });
    add.addEventListener('click', submit);
    const cancel = element('button', 'btn ghost', say('dialog/cancel'));
    cancel.addEventListener('click', () => dialog.close());
    dialog.foot.hidden = false;
    dialog.foot.replaceChildren(element('span', 'grow'), cancel, add);
    dialog.body.replaceChildren(input.wrap, element('p', 'faint pick-hint', kinds[type].searchHint()), list);
    draw();
    input.focus();
  };

  if (types.length === 1) search(types[0]);
  else pick();
}
