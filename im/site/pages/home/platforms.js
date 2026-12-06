// 各个平台在页面上的样子（施工 I-6 中，设计 01 第八节第 2 条「后面的步子照驱动声明的连接设置一步步画」）：驱动报它的配置项
// （Driver::settings，OneBot 是 host、listen、token），这里写每个平台怎么画：角标、名字、新建连接的几步、连接设置的几格、要填到那边的
// 地址怎么拼（照宿主 status 交的 listen、path）。加平台就加一项。
import { element, say } from '../../shell/i18n.js';

export const PLATFORMS = {
  qq: {
    badge: 'Q',
    // 平台的标志：雪碧图里的编号（施工 I-6 补二，2026-10-19 项目主人：原来的字母「Q」要优化）。
    logo: 'logo-qq',
    name: () => say('platform/qq'),
    // 会话页（施工 I-7 上修）：这个平台有哪几种会话，号怎么叫（设计 01 第八节第 7 条：叫法由驱动给），新建、浮窗里说这个平台
    // 自己的规矩（QQ：私聊白名单里的人加 AI 好友自动通过）。没写的照通用的（venueKinds）。
    venues: {
      group: { id: () => say('platform/qq-group-id') },
      private: {
        id: () => say('platform/qq-user-id'),
        searchHint: () => say('platform/qq-private-search-hint'),
        newHint: () => say('platform/qq-new-private-hint'),
        listedHint: () => say('platform/qq-listed-hint'),
      },
    },
    driver: () => say('platform/qq-driver'),
    address: (status) => `ws://127.0.0.1:${status.listen}${status.path}`,
    // 新建连接：选了平台以后的几步。address 是照着填地址的那一步，secret 是粘贴一个密钥、存了就连。
    steps: [
      {
        kind: 'address',
        title: () => say('wizard/qq-address-title'),
        text: () => say('wizard/qq-address-text'),
        next: () => say('wizard/filled'),
      },
      {
        kind: 'secret',
        name: 'token',
        title: () => say('wizard/qq-token-title'),
        text: () => say('wizard/qq-token-text'),
        label: () => say('wizard/token'),
        placeholder: () => say('wizard/token-placeholder'),
        next: () => say('wizard/save-connect'),
      },
      // 你的 QQ 号（施工 I-182，项目主人 11-09，设计 07 第 3.7 节）：写进「本人的平台 ID」，能跳过。
      { kind: 'owner', title: () => say('wizard/qq-owner-title'), text: () => say('wizard/qq-owner-text'), label: () => say('platform/qq-user-id') },
    ],
    waiting: () => say('wizard/qq-wait-text'),
    node: () => say('wizard/qq-node'),
    // 连接设置的几格。
    settings: [
      { kind: 'text', name: 'host', label: () => say('settings/qq-host'), hint: () => say('settings/qq-host-hint') },
      { kind: 'port', name: 'listen', label: () => say('settings/qq-listen'), hint: () => say('settings/qq-listen-hint') },
      { kind: 'secret', name: 'token', label: () => say('settings/qq-token'), hint: () => say('settings/qq-token-hint') },
      { kind: 'address', label: () => say('settings/qq-address') },
    ],
  },
  // Telegram（施工 I-103 样子；I-183 下中：真驱动的新建连接、连接设置，设计 07 第 3.5 节）：没有地址可填，粘贴 BotFather 给的令牌、
  // 选代理，宿主当场照 getMe 查令牌、连没连得上、隐私模式；隐私模式开着的照实提醒。会话的叫法照通用的。
  tg: {
    badge: 'T',
    logo: 'logo-tg',
    name: () => say('platform/tg'),
    driver: () => say('platform/tg-driver'),
    steps: [
      {
        kind: 'bot',
        title: () => say('wizard/tg-token-title'),
        text: () => say('wizard/tg-token-text'),
        label: () => say('wizard/tg-token'),
        placeholder: () => say('wizard/tg-token-placeholder'),
        next: () => say('wizard/tg-check'),
      },
      { kind: 'checked', title: () => say('wizard/tg-checked-title'), next: () => say('wizard/next') },
      { kind: 'owner', title: () => say('wizard/tg-owner-title'), text: () => say('wizard/tg-owner-text'), label: () => say('wizard/tg-owner') },
    ],
    waiting: () => say('wizard/tg-wait-text'),
    node: () => say('platform/tg'),
    settings: [
      { kind: 'bot', label: () => say('settings/tg-bot') },
      { kind: 'secret', name: 'token', label: () => say('settings/tg-token'), hint: () => say('settings/tg-token-hint') },
      { kind: 'proxy', name: 'proxy', label: () => say('settings/tg-proxy') },
      { kind: 'privacy', label: () => say('settings/tg-privacy') },
    ],
  },
  // Discord（施工 I-306，设计 14）：驱动的骨架先挂上了，新建连接的几步、连接设置随 I-308；没有几步的平台不在新建连接里列，这里先给
  // 名字，选平台的下拉里不至于写成 dc。
  dc: {
    badge: 'D',
    name: () => 'Discord',
    driver: () => '',
    steps: [],
    settings: [],
  },
};

/** 平台 `shown` 的标志：有图形的画图形（白色，底色由外面的 class 定），没有的写字母。 */
export function mark(shown) {
  if (!shown.logo) return document.createTextNode(shown.badge);
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('class', 'logo');
  svg.setAttribute('aria-hidden', 'true');
  const use = document.createElementNS('http://www.w3.org/2000/svg', 'use');
  use.setAttribute('href', `#${shown.logo}`);
  svg.append(use);
  return svg;
}

/** 会话的几种通用的叫法：平台没写的照这里。 */
const GENERIC = {
  group: {
    id: () => say('venues/group-id'),
    searchHint: () => say('create/group-search-hint'),
    newHint: () => say('create/new-group-hint'),
  },
  private: {
    id: () => say('venues/user-id'),
    searchHint: () => say('create/private-search-hint'),
    newHint: () => say('create/new-private-hint'),
    listedHint: () => say('venue/listed-hint'),
  },
};

/** 平台 `id` 上有哪几种会话（group、private），每种的叫法；平台没写会话的两种都有。 */
export function venueKinds(id) {
  const declared = platform(id).venues || { group: {}, private: {} };
  return Object.fromEntries(Object.entries(declared).map(([type, words]) => [type, { ...GENERIC[type], ...words }]));
}

/** 平台 `id` 的样子；不认识的照名字凑一个最简单的。 */
export function platform(id) {
  return PLATFORMS[id] || { badge: id.slice(0, 1).toUpperCase(), name: () => id, driver: () => '', steps: [], settings: [] };
}
