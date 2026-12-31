## 通讯平台的桥 `miyu-im`

> 这一页 2026-10-16 从核心仓库 [`miyu-agent/miyu`](https://github.com/miyu-agent/miyu) 搬来（施工 S-6 中）：路径照这个仓库写，指核心里东西的写「核心的 …」；不带路径写的别的图纸（`venues.md`、`protocol.md`、`extensions.md` 这些）、设计（`18-通讯平台.md` 这些）、`O-*` 施工单都在核心仓库的 `docs/` 下。

### 是什么

软件包 `im`（程序 `miyu-im`）：经 OneBot v11 接 QQ 的桥，和终端界面、网页平级的一个头（核心的 `internal/designs/18-通讯平台.md` 第三节、Q17）。它把 QQ 上的人接进场所会话，把她的回复发回 QQ；要不要开口、限流、出站这些和平台无关的部分在群聊内核 `miyu-chat`（`chat.md`），这里只管 QQ 这一头和跟核心的那一头。

状态：图纸，随施工 O-8 起草（2026-10-07）。O-8 只有骨架：终端管理员的私聊、只有文字（第一条）；O-8 补照 `chat.md` 第七条第 1 条改了编号的拼法（第一条第 7、8 条）；WebUI（原来的第二条，O-28 下去掉）随 O-16、O-17 起草，O-16 做了骨架和「连接」页，O-17 做了「终端管理员与白名单成员」页。O-18 改成由核心拉起：经标准输入输出说协议，`miyu im start/stop/restart/status/logs`（第一条，2026-10-08）。O-19 接上斜杠命令：终端管理员的私聊里 `/` 开头的先交核心的 `command.run`（第一条「斜杠命令」，2026-10-08）。O-20 改成用核心交的配置：握手回应的 `config`、推送 `extension.config`，桥不再自己读系统配置和密钥文件，`onebot.*` 四项挪进清单的 `[settings]`（第一条，2026-10-09）。O-21 读场所规则和出厂数据：出厂的、系统的规则文件、出厂参数、违规词表照群聊内核读好、套到场所上，系统的改了下一次用就照新的；`miyu im venue show` 印一个场所每一项的值和来处（第一条「场所规则和出厂数据」，2026-10-09）。O-22 把群消息记进场所会话：一律旁听、不开回合，名字、@、引用、带的东西记进场所的格，群里的斜杠命令照私聊的办法交，撤回记 `venue.recalled`，私聊也带上场所的格（第一条「群消息」「撤回」，2026-10-09）。O-23（上）群里叫她就回：订阅群会话、从日志投影、过进站链、判走哪条路，终端管理员冲她来的开一轮，她的回话照纯文本拆段发回群里、记 `venue.delivered`，每判一条记 `ext.im.chat.decided`；要问判官的两条路只记判断（第一条「群里怎么叫她」，2026-10-09）。O-23（下）接上判官：线路规程四种分开走，同一个人补发的照群聊内核顶替，要问判官的经核心的 `model.call` 问、读回答算分，`ext.im.chat.decided` 记全（第一条「群里怎么叫她」第 10 到 14 条，2026-10-09）。O-23（补）判官带人格：群会话用的人格照订阅回应记下，原文经 `persona.read` 读、记一阵，夹进判官的请求，场所规则写了 `judge = { persona = false }` 的群不带（「群里怎么叫她」第 1 条、第 12 条第 3 款，2026-10-09 项目主人定）。O-25（上）接上出站链：她的每一条话（群、私聊）先过群聊内核的出站链（清理、去重、引用和 @），过了的照纯文本拆段、第一段带上引用和 @，丢了的记一行运行日志；群里的命令回执发出 3 秒后撤回（第一条「群里怎么叫她」第 9 条、「怎么走」第 10 条、「斜杠命令」第 7 条，2026-10-09）。O-25（中）接上出站队列：她要说出去的一切（群里她的话、限流的提示、命令回执，私聊的回话）先记 `ext.im.venues.queued` 再交 NapCat，失败、过期的记 `ext.im.venues.failed`；她被禁言（`group_ban` 通知）记 `ext.im.venues.muted`、`unmuted`，禁言时这个群的出站排着、进站链照它算；没连着的排着、连上了发；排着的过了 `queue_expire_seconds` 作废；去重照入队算（第一条「出站队列」，2026-10-09）。O-25（下）接上退信和贴表情：她的话没发出去的，经核心的 `session.note` 给那个会话记一块 `undelivered` 事实，她下一步看到；群里判过要回、主触发是冲她来或续聊的，在她要回的那一条上贴表情，她回了第一段、那一轮完了或者过了 `reaction_seconds` 摘掉（第一条「退信」「贴表情」，2026-10-09）。O-26 接上提供者和「不说话」：桥起来时经 `provide` 登记自己的工具，核心反向发来的 `tool.call` 当场答；头一件是 `skip_reply`，她调了，这一轮什么都不发（第一条「提供者和不说话」，2026-10-09）。O-27 改叫法、接上白名单成员（2026-10-10 项目主人定）：「主人」叫终端管理员、「自己人」叫白名单成员，配置键 `im.trusted` 改名 `im.whitelist`；白名单成员能私聊她（第 7 条）、加好友自动通过（「好友请求」）、睡觉时间里群里也放行、群里冲她来的不过判官（「群里怎么叫她」第 3、14 条）。O-28（上）做了接入通讯平台 的后台页（2026-10-10 项目主人定，设计 30 第十三节、`package-pages.md`）：清单写 `icon`、`[page]`，页面在 `im/page/`，桥握手以后经 `package.methods` 登记 `status`、`connection.token`，答核心转来的 `method.call`（第一条「后台页」）；O-28（下）去掉了桥自己的网页（原来的第二条 WebUI：`im.web` 端口、自己的登录和一次性码、`/status`、`/token`、`/apply`、`/human`、`/ws` 转给核心、`miyu im web`），设置和状态只在网页「软件后台」里接入通讯平台 的页面（第一条「后台页」、第二条，2026-10-10）。O-28（补）加回 `miyu im web`：跑旁边的 `miyu web --package im` 打开那一页，`start`、`status` 末尾说用它打开（第一条「对外的样子」，2026-10-10 项目主人定）。下载图片和文件、后台页的其余几页随后面的步子。 O-47 收紧出站（2026-10-17 项目主人定：QQ 里只有她说的话和管理员跑命令的回执）：不发限流提示，命令被拒只回给终端管理员和 `managers`，群里回执撤不撤照 `im.recall_receipts`（出厂只撤 `clear`、`clear-memory`），去掉 Markdown 转纯文本，去掉末尾的一个 `。`（群聊内核的出站链，`chat.md` 第五条）。 O-48 撤回、禁言只做动作（2026-10-17 项目主人定）：不挡人，撤回能给 `msg`（先核对在不在这个会话里）、禁言能给 `user`（「平台工具（一）」）。 O-49 群名、群号带给她：群会话 system 尾部一段 `<venue>QQ group "…" (…)</venue>`，经核心的 `system.append`（「群名」）。 O-50 禁言：禁、解各记一块事实（谁、多久；怎么解、谁解），到点补记解禁；禁言以后 5 分钟以内判了要回的排着，解禁以后同一个人的并成一条、最多回 3 条、别人的算限流，多的不出声地丢掉（「禁言」）。 O-51 发图：工具结果里她发出去的图（表情包包的 `sent`）一张一条走出站队列发进 QQ，表情包带 `sub_type=1`（「发图」）。 O-52 `chat.hook.inbound` 多带 `media`（带的东西：第几样、种类、平台编号、名字、大小），别的包照它经 `chat.action` 取图（「挂接点」第 3 条）。 O-53 冒充提醒：名字借了终端管理员的、她的群名片的，在那一条后面记一块 `impostor` 事实（「冒充提醒」）。 O-51 补：核心钉到 4a691ddc（W-6 再补），终端管理员私聊里的表情包也发得出去。 O-54 头像和群成员：`avatar` 存头像进工作区、答路径，`members` 列群成员（号、名字、身份）（「头像和群成员」）。 O-55 @ 指定的人：`mention` 核对群成员，她这一轮下一句话开头 @ 他们（「@ 指定的人」）。 O-56 主动发消息：`chat_send`（她给好友、她在的群发）和给别的包的 `chat.send` 走同一条路，对方的场所会话记一块 `reached`（「主动发消息」）。 O-58 上场所卡片的后端（2026-10-17 项目主人定）：白名单里的群、白名单成员一个场所一张卡，「其他群」一张兜底（出厂关着）；群白名单、白名单以外的群、两档限流从配置项挪进卡片；卡片由桥存、拼成规则，后台页经 `cards.get`、`cards.save` 读写；附加提示词放进场所会话的 system 尾部（「场所卡片」）。 O-59（上）长文转成图：场所卡片多「长文」「阈值」两格（出厂转成图、300 个字），超过的回话经核心的 `package.call` 调渲染包 `miyu-render.markdown` 画成几页，一页一条图片段走出站队列，第一页带全文和引用、@；画不成的照拆段发（「长文」，2026-10-18 项目主人定）。 O-58（下）场所卡片的两页：终端、网页里的整页「QQ 群」（`/qq-groups`）、「QQ 私聊」（`/qq-friends`），一张卡一项、几组表单各自保存，加一个群、加一个人（加进白名单）、删掉（「场所卡片的两页」，2026-10-18 项目主人定分两页、命令名）。 O-59（下）长文的第三种「合并转发」，命令回执、主动发消息（`chat_send`、`chat.send`）太长的照那个场所的长文办（「长文」第 6 到 8 条）。 O-57 仅发送最终消息：开了的场所只发她这一轮最后那段，调工具时说的话不发；群出厂开、私聊出厂关，三种卡都能改（「仅发送最终消息」，2026-10-18 项目主人定）。 O-58（补二）去句号从卡片挪成配置项 `im.strip_period`（通用，管所有场所），卡片上「接话」改叫「回复」（2026-10-19 项目主人定）。 O-60「其他私聊」卡：陌生人（不是终端管理员、不在白名单里的人）私聊照这张卡接，出厂不回复；接了的照群里的进站链判睡觉时间、限流，两页的私聊页最前面多这一项（「陌生人的私聊」，2026-10-19 项目主人定）。 I-1 照设计 01（接入通讯平台 统一成接入通讯平台）：挂接点、给别的包调的方法从 `qq.*` 改名 `chat.*`，工具 `qq_send` 改名 `chat_send`；交给别的包的参数、`chat.venue` 的回答带 `platform`（现在只有 `qq`），别的包写了别的平台的拒 `bad_params`（`extending.md`）。

### 在哪

| 代码 | 管什么 |
|---|---|
| `crates/miyu-im/`（第 5 层，头） | 宿主：和平台无关的那些（施工 I-2 下拆出来）；不依赖驱动 |
| `crates/miyu-im-onebot/` | OneBot v11 的驱动（施工 I-2 下）；I-183 上以前程序 `miyu-im` 和集成测试也在这里 |
| `crates/miyu-im-app/`（I-183 上） | 程序 `miyu-im`：把各个平台的驱动交给宿主（`src/main.rs` 一行）；起真程序的集成测试、测试用的程序 `miyu-im-test-hook` 也在这里 |
| `crates/miyu-im-app/build.rs`（LW-IM-4） | 程序 `miyu-im` 的链接参数：Linux x86_64（glibc）的 release 加 `-z pack-relative-relocs`，重定位表打包成 RELR（`.rela.dyn` 原来 400 KB，起来时整张读进内存）；要 glibc 2.36 以上，im 跟着核心发，核心在 Linux 上的基线是 2.39。别的系统、debug 不加 |
| `crates/miyu-im/src/chat.rs`、`chat/`（I-2 上） | 和平台无关的数据：一条消息、事件、段、发给谁；一个机器人号的一条连接 `Link`（`chat/link.rs`，宿主只经它碰平台；I-82 起除了发、对端是谁、关掉都有默认，答 `CallError::Unsupported`，接新平台只写做得到的几样；消息编号是字，撤回、贴表情、取一条带上聊天；头像 `Link::avatar(Face)` 由驱动给，QQ 照地址模板）、连着的号 `Bots`、平台名和照它拼的编号 `Platform`（I-2 下）、几个平台和各自连着的号、能力表 `Platforms`（I-82：`can` 照驱动报的能力表查，宿主撤回执、贴表情、长文转合并转发以前先查，做不到的不撤、不贴、照拆；I-70 上：照名字、照场所编号的第一段找平台，找号不跨平台，别的包调的方法只给号时照 `platform` 认）；宿主测试用的假连接 `chat/fake.rs`（I-70 中上起特性 `fake` 打开给驱动的集成测试用，发一句字也进队）；平台上的号 `Id`（`chat/id.rs`，I-79：群、人、机器人的号一律当字，非空、最长 48 字节、不含 `:`、空白和控制字符，宿主不解析；整数写法的写成 JSON 时照旧是数（超过 2⁵³ 的写成字），读的时候数、字都认；整数写法的照数排在前面。驱动在边上照自己的平台换，OneBot 照整数读写） |
| `crates/miyu-im/src/driver.rs`（I-2 下） | 宿主和驱动之间：`Driver`（平台名、接一个连接）、`Gate`（驱动从宿主拿的几样；I-70 上起 `Gate` 知道自己是哪个平台，交来的事、平台事件带上它，驱动不用改）。I-70 中上起宿主挂几个驱动，一个驱动一个 `Gate`：各自的平台、连着的号、报的状态、状态目录、模板，配置照这个 `Gate` 的平台取（`Gate::config`、`Gate::default`）；交给跟核心的那一头的通道、说给人听的、叫状态文件再写的几个共用 |
| `crates/miyu-im-onebot/src/onebot/wire.rs`、`im/replies.rs`（I-2 上） | OneBot 的一条连接 `Wire`：宿主要做的事照 OneBot 拼动作、回应读成宿主认的样子 |
| `crates/miyu-im/src/program.rs`（I-84 从 `crates/miyu-im-onebot/src/main.rs` 挪来） | 程序的入口：`main(drivers)` 收程序带的驱动（照先后，第一个是后台页、`access` 照的那一个），配置项默认值、工具照每个驱动各一份；`crates/miyu-im-onebot/src/main.rs` 只剩一行，交 OneBot 一个驱动，接新平台就是多列一个驱动（I-183 上挪成 `crates/miyu-im-app/src/main.rs`）。先找资源目录、读给人看的字（照系统的语言），再认子命令。`serve`（只由核心拉起，O-18）：装运行日志、读 `bridge.json` 和清单里 NapCat 端口的默认值（O-20），标准输入输出交给 `serve.rs`，握手回了语言就照它说（O-20）；`start`、`stop`、`restart`、`status`（O-18）交给 `control.rs`；`logs [-f]`（O-18）交给 `logs.rs`；`venue show <场所>`（O-21）交给 `venue.rs`；`web`（O-28 补）交给 `web.rs`，找的是自己真实位置旁边的 `miyu`（和拉起核心找的同一个），不读数据根；`-h`、`--help` 印用法（O-18）。`serve` 握手以前还读出厂的场所规则、出厂参数、违规词表（`rules.rs` 的 `Factory`，O-21） |
| `im/package.toml`（O-18） | 软件包清单：`process` 包，子命令 `onebot`、程序 `miyu-im`，`[process] args = ["serve"]`、`start = "manual"`；`[settings]` 三项（O-20 挪过来四项；O-27 `trusted` 改名 `whitelist`；O-28 下去掉 `web`）；`capabilities` O-23 多 `events.write`、O-26 多 `tools`、O-43 上多 `packages.call`（挂接点）；O-42 多 `[export]`；O-28 上多 `[package] icon`、`[page] dir`（「软件包清单」「后台页」） |
| `im/page/`（O-28 上；I-179 删了，后台页由 im 自己的网页服务给，清单写 `[page] server = true`） | 后台页：`index.html`、`app.js`（通道、页签、颜色和明暗）、`connection.js`（「连接」）、`whitelist.js`（「白名单成员」）、`texts.js`（三种语言的字）、`style.css`，原生 JS 的模块（「后台页」）；资源目录最上一层的 `packages/` 整个不进登记簿（`xtask/src/ledger.rs`：给人看的、给浏览器的），门禁不用改 |
| `crates/miyu-im/src/settings.rs` | 桥用的配置（O-20；I-70 中上起清单的默认值照几个驱动各一组读，`Defaults::drivers`）：握手交来的 `config`、推送来的 `extension.config` 照键读成 NapCat 的端口、令牌（`Settings`；网页的端口 O-28 下去掉），没有的、`null` 的端口照清单 `[settings]` 的默认值（`Defaults`，照包文件夹里自己的清单 `package.toml` 读，施工 S-6 上），令牌没有就是没有；`im.whitelist`（O-27 以前叫 `im.trusted`）读成白名单成员的平台身份（`whitelist`，O-23：跟核心的那一头照它认白名单成员） |
| `crates/miyu-im/src/tuning.rs` | 读 `bridge.json`：桥自己的数（O-33 多取东西三格；O-16 多的 `web` 一格 O-28 下去掉；O-23 下多判官的全局并发、排队等多久两格；O-23 补多判官带的人格原文记多久；O-25 上多命令回执几秒后撤回一格；O-25 中多出站排着的多久过期一格；O-25 下多贴的表情、多久摘两格） |
| `crates/miyu-im/src/serve.rs` | 起来：经核心亲手给的管道（标准输入输出，O-18）握手、开 NapCat 的监听（O-28 下起只开这一个；I-70 中上起收几个驱动 `Serve::drivers`，照先后一个一个起，一个一个 `Gate`，平台名重了的、一个都没有的握手以前就起不来），把几样接起来；推来的配置交给 `current.rs`，端口变了另起一个任务当场换（O-20，`running/rebind.rs`），开好的新监听换掉旧的；状态文件跟着写（O-18）；桥手里的状态（`running.rs`）造好以后交给后台页的方法、发 `package.methods`（O-28 上）；核心关了管道就停，跟核心的那一头崩了就退 |
| `crates/miyu-im/src/dirs.rs`（I-121） | im 自己的状态目录、日志目录、配置目录：照核心拉起时给的 `MIYU_STATE_DIR`（过渡期间认旧名字 `MIYU_PACKAGE_STATE`）、`MIYU_LOG_DIR`、`MIYU_CONFIG_DIR`（I-122），只认绝对路径；没给的照核心的门面 `DataRoot::package_state`、`package_logs`、`extension_stderr`、`package_config` 算同一处。im 不再自己拼数据根里的子路径（核心设计 55） |
| `crates/miyu-im/src/status_file.rs`（O-18） | 状态文件：im 的状态目录（`dirs.rs`，I-121）里的 `status.json`：起来时、NapCat 连上断开、问到是哪个实现、换了端口时（推送来的）照这一刻写；I-70 中上起每个驱动一格 `drivers.<平台>`，顶上照旧是第一个驱动的（「状态文件」） |
| `crates/miyu-im/src/control.rs`（O-18） | `start`、`stop`、`restart`、`status`：照终端的样子连核心，调 `extension.start`、`stop`、`restart`、`status`（I-289 起，原来 `enable`、`disable`）；`status` 再读状态文件；照回应说，`start`、`status` 末尾接设置在哪那一句（O-28 补） |
| `crates/miyu-im/src/web.rs`（O-28 补） | `web`：跑交进来的 `miyu`，参数 `web --package im`，标准输入输出照原样接着，退出码照它的；跑不了的说 `web/no-miyu`、退出码 1 |
| `crates/miyu-im/src/logs.rs`（O-18） | `logs [-f]`：印运行日志，标准错误那一份有内容的先另起一段；`-f` 跟着看 |
| `crates/miyu-im/src/import_records.rs`（I-127） | `records import <文件>`：读文件、交 `records/import.rs` 导，照系统的语言说导了几样、跳过几条，有不对的行说第几行 |
| `crates/miyu-im/src/current.rs`（O-16 补二，O-20 改） | 桥手里最新的配置：握手交来的那一份，推送来了照它换（O-20）；NapCat 的监听、后台页的方法、换端口共用。I-70 中上起驱动的配置照平台各一份：推来的变了哪个平台的，只换、只通知那个驱动 |
| `crates/miyu-im/src/running.rs`（O-28 下，从 `web.rs` 挪出来） | 桥跑着的样子（`Running`）：实际听的 NapCat 端口、连着的机器人号、桥手里最新的配置、桥自己的数；后台页 `status` 的数据（`Running::status`），状态文件、换端口都照它。I-70 中上起记几个驱动（`Station`：平台、连着的号、报的状态），只说一个的照第一个（`Running::first`；页面也照它，分平台是 I-70 下的事） |
| `crates/miyu-im-onebot/src/listen/accepting.rs`（I-3，从宿主的 `serve.rs`、`running/rebind.rs` 挪来） | 驱动起来：开端口、说听上了、接连接；推来的端口变化开新的换掉旧的，开不了的不换；端口、有没有令牌报给宿主。I-81 下起一个连接一个端口：每个端口一个任务接连接，连进来的照那个端口的令牌比；推来新的连接表先照端口认出没变的，剩下的新旧照先后配对换（同一个端口换地址的先关旧的再开新的，开不上的把旧的开回去，AUD-2），多出来的旧端口关掉，关端口、换地址已经连着的不断；`status` 多 `connections` |
| `crates/miyu-im-onebot/src/listen/tokens.rs`（AUD-2） | 每个听着的端口现在的令牌：连进来的照它比；换上新的连接表时告诉连着的各条，自己那个端口还在表里、令牌不再是连进来时出示的（换了、删了）就断开，端口不在表里了的不断 |
| `crates/miyu-im-onebot/src/settings.rs`（I-3，从宿主的 `settings.rs` 挪来） | OneBot 驱动自己的配置项（`listen`、`token`）：宿主挑出来交过来的读成端口、令牌。I-81 下起连接表 `hosts`、`ports`、`tokens`（设计 07 第 7.7 节，`Settings::all`）：照 `ports` 算几个连接，`ports` 没写过的照原来三项当一个 |
| `crates/miyu-im-onebot/src/listen.rs` | NapCat 反连进来的那一下：路径、令牌（和桥手里最新的比，O-20）、升级 |
| `crates/miyu-im-onebot/src/listen/connection.rs` | 一条 NapCat 的连接：回应、消息（私聊、群，O-22）和撤回（O-22）、别的事件各交给谁，连上就问 `get_version_info`（回的实现、版本记在这条连接上，后台页的 `status`、状态文件用）；一个机器人号一条连接，新的顶掉旧的；号认出来了（`X-Self-ID` 或第一条事件）告诉跟核心的那一头（`Event::Connected`，O-25 中：这个号排着的照先后发） |
| `crates/miyu-im-onebot/src/onebot.rs`、`im/text.rs`、`im/calls.rs` | OneBot v11 的事件和动作：认一帧（私聊、群消息带上事件的 `time`、发的人的名字和认出来的段，撤回，O-22；她被禁言、解禁的 `group_ban`，O-25 中；好友请求、群邀请，O-27）、读出私聊的文字、写 `send_private_msg`、`send_group_msg`（O-22；O-25 上第一段能带引用和 @：`Lead`）、`delete_msg`（O-25 上）、`set_msg_emoji_like`（O-25 下）、`set_friend_add_request`（O-27）、调用和回应按 `echo` 配对；平台的名字 `qq`（`PLATFORM`）只写在 `onebot.rs`。几个小函数照它拼编号：`venue(种类, 号) -> Result<Venue, FormatError>`（O-22）、`private_venue(号) -> Result<VenueId, FormatError>`、`person(号) -> Result<ExternalId, FormatError>` 经群聊内核拼（`Venue::new`、`miyu_chat::person`），`command_id(机器人的号, 消息编号, 时刻) -> String`（第 7、8 条）；反过来认的两个（O-32）：`bot_of(命令编号) -> Option<Id>`（`qq:<机器人的号>:…` 的第二段，I-79 起号是字）、`to_of(&Venue) -> Option<To>`（场所发到哪） |
| `crates/miyu-im-onebot/src/onebot/segments.rs`（O-22） | 认消息段：正文（字、@、占位）、引用、@全体、带的东西（「群消息」第 2 条）；合并转发的编号和内联的消息（O-34） |
| `crates/miyu-im-onebot/src/onebot/forwards.rs`（O-34） | 合并转发里的消息：`get_forward_msg {id}`、回应的 `data.messages`；一条（节点）是谁发的、段是哪些（NapCat 回的完整消息和发合并转发那种 `node` 写法都认） |
| `crates/miyu-im-onebot/src/onebot/members.rs`（O-22） | 群成员的名字缓存：按群、按号记一阵；`get_group_member_info` 的参数和回应里的名字（「群消息」第 5 条）；O-31 多记身份（群主、管理员，「平台工具（一）」第 7 条） |
| `crates/miyu-im/src/core.rs`、`core/route.rs` | 跟核心的那一头：在给的管道上（`Pipe`：程序里是标准输入输出，O-18；测试里是内存里的管道）握手、不带凭据，取握手回应的 `config`（O-20）、桥自己的 `account`（第 7 条），私聊带 `as`、`venue` 的 `session.send`（O-22 带 `venue`）、她的回复发回去；推来的 `extension.config` 交给 `serve.rs`（O-20），`im.whitelist` 自己记一份（O-23），换了的私聊找过的会话都忘掉（O-27）；`core.rs` 交出留着的一个会话的推送（O-23，「群里怎么叫她」第 3 条）；`core.rs` 读的一头读到核心发来的请求交给 `core/provider.rs` 当场答（O-26，「提供者和不说话」第 2 条）；O-36 起 `core.rs` 能一起交出一个群的主线连同它几条支线留着的推送，`route.rs` 把子会话推来的交给 `route/lanes.rs`（「群里怎么叫她」第 1 条）；等回应时来的事件推送只看一眼方法、会话，留原文，取的时候一条一条解（I-98，`core/incoming.rs`：订阅补来的整份日志不再同时以 `Value` 活着） |
| `crates/miyu-im/src/program.rs`（I-98） | 起运行时以前照核心那一套调堆（`miyu_client::heap::tune`）；起来补完日志（`revive`）以后在别的线程上 `trim` 一次，空着的还给系统 |
| `crates/miyu-im/src/settle.rs`（LW-IM-1） | 安静下来还堆：跟核心的管道上每读到一行叫一声（`core.rs` 的读的一头），叫过以后 `settle_millis` 没有动静，在阻塞线程上 `trim` 一次；没动静时一直睡着，不定时醒。2026-11-23 量过：5 个群灌 5000 条、安静以后线程分配区驻留 21 MB、活着的 5.6 MB，原来只在补完日志后还一次 |
| `crates/miyu-im/src/core/provider.rs`（O-26） | 桥当提供者：起来时经并着发的调用口发 `provide`，写出去就交回等回应、记运行日志的那一段；核心发来的请求（`tool.call`、别的方法）的回应，`tool.cancel` 记一行调试日志（「提供者和不说话」第 1、2 条）；`method.call` 交给 `core/methods.rs` 答（O-28 上） |
| `crates/miyu-im/src/core/hooks.rs`、`core/route/packages.rs`（O-43 上） | 挂接点：照总线上的名字记谁挂在哪（订阅 `bus`、推来的 `bus.changed`、掉了队重订；I-212 以前照软件包列表），`chat.hook.event` 原样交通知、请求（「挂接点」） |
| `crates/miyu-im-onebot/src/bin/miyu-im-test-hook.rs`（O-43 上） | 测试用的别的包的程序：握手、登记方法、照参数答 `method.call`、记下收到的；发版不带 |
| `crates/miyu-im/src/core/route/shown.rs`（O-46） | 她给人看的文件发进 QQ：认 `file.shown`、经 `blob.get` 读、发图片段或传文件、发不了的记 `unshown` 事实（「展示」）；I-130 起也办 `qq_send_file` 交的本机文件（路径原样交 NapCat，不读进来） |
| `crates/miyu-im/src/core/route/sent_files.rs`（I-247） | 她传成了的文件（名字、字节数）按场所记在内存里，私聊里认下载的回执（「怎么走」第 7 条之前的「下载的回执」） |
| `crates/miyu-im-onebot/src/onebot/poke.rs`（I-248） | 戳一戳：戳她的认成戳的人发来的一条（`Posted::poke`，编号照 `chat::poke_number` 编：负的毫秒数、同一毫秒往下数，比 32 位整数小，AUD-3），取 `raw_info` 里的后缀；群里戳别人的认成一件 `poked`（「戳一戳」） |
| `crates/miyu-im-onebot/src/tools/send_file.rs`（I-130） | `qq_send_file {path}`：只认会话工作区里的普通文件（真实位置比、链接解开再判），判过的硬链接进驱动状态目录的 `outbox/` 钉住、链接好再核一遍 inode，NapCat 从本机连进来才传，交 im 另起任务传（「传文件」） |
| `crates/miyu-im/src/core/route/steering.rs`、`voicing.rs`（O-43 中、下） | 进站、出站挂接点的那一队：另起任务问、照先后交回来再判、再过出站链（「挂接点」第 3、4 条） |
| `crates/miyu-im/src/core/route/pushed.rs`（O-43 下，从 `route.rs` 挪出来） | 核心推来的一条怎么分：配置、平台工具、软件包列表、给别的包调的方法、群和私聊会话的事件、掉了队的再订阅 |
| `crates/miyu-im/src/core/route/exports.rs`（O-42） | 给别的包调的方法：`chat.action` 读参数、另起任务经机器人号的连接调动作、原样交回；`chat.venue` 照场所会话的表答（「给别的包调的方法」）；`exports/media.rs`（I-39）`chat.media` 取一张图和来历，I-154 起大图带 `offset` 分段交（`media/pages.rs`：一段 512 KiB，答带 `size`、`eof`；不带 `offset` 的大图拒 `too_large`，核心收一行最多 1 MiB，整张塞一行会把 im 断开；取到的留两分钟） |
| `crates/miyu-im/src/core/methods.rs`（O-28 上） | 后台页调的方法（O-42 起连给别的包调的两个一起登记、认出它们交给跟核心的那一头）：`package.methods` 的参数，写出去就交回等回应、记运行日志的那一段；`method.call` 照方法名答（`status`、`connection.token`），桥手里的状态（`Running`）造好以后交进来（`Methods::ready`）（「后台页」第 2 条） |
| `crates/miyu-im/src/core/caller.rs`（O-23 下） | 并着发的调用口（`Caller`）：问判官的任务经它调 `venue.records`、`model.call`，不等跟核心的那一头手上的事；回应照编号分给等它的那一个，等不到了的回应来了丢掉（「群里怎么叫她」第 12 条，「施工时定的」第 86 条）；O-26 多一步 `send`：写出去就交回等回应的那一段（`provide` 用，「提供者和不说话」第 1 条） |
| `crates/miyu-im/src/core/route/private.rs`（O-36 从 `route.rs` 挪出来） | 一条私聊：拼场所、套规则、带上场所的格，交 `submit`（「怎么走」第 6 到 8 条） |
| `crates/miyu-im/src/core/route/session.rs`（O-22 从 `route.rs` 挪出来） | 找会话：`venue.session`（私聊认陌生人，白名单成员的照接、照场所规则带人格、预设、工作区（O-27），别的私聊带 `profile: true`（O-39）；群的规则写错只记一行）、订阅私聊的、群的从头订阅（O-23）、会话不在了再找一次 |
| `crates/miyu-im/src/core/route/revive.rs`（O-32） | 起来就订阅：握手以后经 `venue.sessions` 列出名下的场所会话和终端管理员的私聊，群的从头订阅，白名单成员的、终端管理员的私聊（`venue.binding` 认）从头订阅一次；订阅补来的那一段补完了，认出发到哪，期限以内、没入队的她的话补发（「群里怎么叫她」第 1 条、「出站队列」第 6 条） |
| `crates/miyu-im/src/core/route/backlog.rs`（O-32） | 订阅补来的那一段（纯逻辑，期限由调的一方算好交进来）：场所照 `session.created`、机器人号照最近一条人话的命令编号；期限以内的她的话；同一回合入队了的正文（O-36：别的线的不算），拆出来的段入队过的不再发 |
| `crates/miyu-im/src/core/route/group.rs`、`route/names.rs`（O-22） | 群消息：套场所规则、找会话、正文里的 @ 写成名字（缓存里没有的问 NapCat）、记成旁听（「群消息」），记下了交给 `called.rs` 判（O-23） |
| `crates/miyu-im/src/core/route/projection/echo.rs`（I-28） | 复读和「她已经在回的」：每条人话的正文指纹、最近 200 条的正文开头；这一条是不是在复读（「群里怎么叫她」第 5 条）、她回的那一条后来有没有别人跟着复读（第 9 条：回一串复读不引用、不 @）、判过要回还没回完的几条交判官（第 12 条） |
| `crates/miyu-im/src/core/route/projection.rs`（O-23） | 从日志投影一个群（纯逻辑）：人说的话谁发的、是不是终端管理员、什么时刻，开过的回合，主线这一轮回的是谁，她的回复，她发过的平台编号，判过要回、她还没回完的（O-23 下），她被禁言到什么时候（O-25 中）；她新说的话交出来，O-25 上连同出站链要的：她回的那一条、那之后的动静、这一轮入队了的（O-25 中照 `ext.im.venues.queued`，桥入队记成了先算进去）（「群里怎么叫她」第 1、2、9、11 条）；O-36 多记主线自己的会话编号，照 `(line, turn)` 认是哪条线的哪一轮 |
| `crates/miyu-im/src/core/route/projection/window.rs`、`core/route/quoted_sender.rs`、`crates/miyu-im/src/records/quoted.rs`（LW-IM-7） | 投影只留一个窗口：人说的话留最近 `window_hours`（出厂 25）小时、至少最近 `window_floor`（出厂 500）条，开过的回合留最近 `window_hours` 小时，更早的丢掉；回合只记触发的人和是不是终端管理员。不丢的：她的回复（冷静照全部回复按半衰期加，半衰期最长一天）、她发过的平台编号（跟她说了多少走）、说过话的人那张表（每个人最近一次写的名字、说过带 `owner` 的话没有、终端管理员用过的名字；`name_of`、`is_admin`、`admin_names` 照它答，大小跟群里说过话的人数走）。叫她做的那一条引用了丢出窗口的一条：路由照平台编号去聊天记录库找人说的那一条（`mine` 是 0、时刻落在投影收到的第一条到丢掉的最晚一条之间，前后各放宽 10 分钟），找到的照它认发的人，`chat.venue` 查完再答；库里找不到（被清理过、没记上、打不开）的照「不知道是谁」（`sender` 是空的、`null`），这是和一条都不丢时唯一可能不一样的地方。撤回的那一条丢出窗口了的，投影认不出，路由什么都不做：判过要回的、排着的都是刚来的，丢出窗口的那一条本来就没有在判、在排的，「这一轮只在回它」也不会是它，结果和原来一样。起来时照旧从序号 0 补日志、照同样的规则丢，表跟着建回来，不落盘 |
| `crates/miyu-im/src/core/route/projection/track.rs`（O-36，从 `projection.rs` 挪出来） | 一条线这一轮的样子（纯逻辑）：在跑的那一轮（回合编号、回的人、她回的那一条、在回的几条）、并进来的几条、这一轮入队了的；主线、每条支线各一份，开一轮、并进、完了同一个算法（「群里怎么叫她」第 2 条） |
| `crates/miyu-im/src/core/route/projection/lanes.rs`（O-36） | 主线投影里的支线（纯逻辑）：分叉记一条、抄进去的记进序号对照表、支线推来的事件换回主线序号收进来、封存了去掉；分派要的 `Lines`；开轮带的事实指哪几条；抄进支线用的人话留到用不着为止（「群里怎么叫她」第 2 条「支线」） |
| `crates/miyu-im/src/core/route/lanes.rs`（O-36） | 分派和支线的那一头：判下来要回的照 `dispatch` 做（开主线带事实、并进主线、抄进支线并进、分叉、订阅、抄、带事实开支线），支线刚封存的重新分派一次；子会话推来的事件交给投影、表情、「不说话」，她在支线说的话照主线发；封存了退订（「群里怎么叫她」第 1、7 条） |
| `crates/miyu-im/src/core/route/decide.rs`（O-23） | 判一条（纯逻辑）：过进站链、加值项，O-23 下多线路规程、顶替、额度满了，走哪条路、结论（第 5、6、10、11、14 条） |
| `crates/miyu-im/src/core/route/discipline.rs`（O-23 下） | 线路规程（纯逻辑）：四种各留下哪些条件、看不看顶替、走哪条路（第 10 条） |
| `crates/miyu-im/src/core/route/body.rs`（O-23 下，从 `decide.rs` 挪出来） | `ext.im.chat.decided` 的 `body`（纯逻辑，第 7 条那张表） |
| `crates/miyu-im/src/core/route/called.rs`（O-23） | 叫她：群消息记下以后，照场所规则、投影、这一条填好交 `decide.rs`，记判断，开一轮（限流提示 O-47 去掉）；要问判官的交给 `judges.rs`（第 3 到 8、11 条）；`Ctx.muted` 照投影（O-25 中） |
| `crates/miyu-im/src/core/route/judges.rs`（O-23 下） | 在判的：桥内存里的 `Judging`、问判官的任务、全局的名额（第 11、12 条）；群会话用的人格（O-23 补，第 1 条） |
| `crates/miyu-im/src/core/route/ask.rs`（O-23 下） | 问一次判官（一个任务）：排队、`venue.records`、带上人格（O-23 补）、拼请求、`model.call`、读回答、重试（第 12、13 条）。排着的那一段只带交进来的几样（放在堆上的一块，LW-IM-6），问的那一大段占到名额才分配；先后、排队的时限、耗时都照原来从交给判官那一刻算 |
| `crates/miyu-im/src/core/route/persona.rs`（O-23 补） | 判官带的人格的原文：`persona.read` 读，读到的记一阵，几个问判官的任务共用（第 12 条第 3 款） |
| `crates/miyu-im/src/core/route/judged.rs`（O-23 下） | 判官回来了：算分、记判断、回的开一轮；被放下的丢掉（第 7、11、13 条） |
| `crates/miyu-im/src/core/route/speak.rs`（O-23） | 群会话推来的事件：收进投影，她新说的话过出站链（O-25 上，`outbound.rs`）、照纯文本拆段，一段一条入队（O-25 中，`sending.rs`），第一段带引用和 @，NapCat 回了成功的记 `venue.delivered`（第 1、9 条）；私聊里她的话也从这里过出站链、入队（「怎么走」第 10 条，O-25 上）；这一轮不说话了的不发（O-26，`quiet.rs`）；补完以前推来的她的话照补发那条路发，不知道发到哪的记一行（O-32 补） |
| `crates/miyu-im/src/core/route/platform.rs`（O-31） | 平台工具（一）做不做、对谁做（纯逻辑）：叫她做的那条、谁叫的，撤回、禁言、戳一戳的目标和不做的那一句（「平台工具（一）」第 3、4 条） |
| `crates/miyu-im/src/core/route/bindings.rs`（O-31） | 问到的「是不是终端管理员」：按号记 `binding_seconds`（纯逻辑，钟由调的一方交；「平台工具（一）」第 3 条） |
| `crates/miyu-im/src/core/route/projection/origin.rs`（O-31） | 投影交给平台工具的两样（纯逻辑）：叫她做的那条连同引用、@，某人是不是终端管理员（「平台工具（一）」第 3、4 条） |
| `crates/miyu-im/src/core/route/acting.rs`（O-31） | 平台工具（一）的那一头：核心转来的 `tool.call` 收投影、交 `platform.rs` 定，不做的当场答；做的另起任务问身份、调 NapCat、答核心（「平台工具（一）」第 2、5、6 条） |
| `crates/miyu-im/src/core/route/pictures.rs`（O-33） | 冲她来的那条给原图：群里冲她来的、私聊收下的，这一条和它引用的那一条（`get_msg` 现认段）里的图取来、存成 blob，`session.send` 的 `attachments` 带上（「平台工具（二）」第 3 条） |
| `crates/miyu-im/src/core/route/forwards.rs`（O-34） | 合并转发的展开：群消息、私聊交 `session.send` 以前，照内联的或者 `get_forward_msg` 取出来，照限额和核心的整条上限写进场所的格的 `forwards`（「群消息」第 2 条） |
| `crates/miyu-im/src/core/route/quoted.rs`（I-238；私聊的 I-245） | 引用的那一条的内容：群消息、私聊引用了一条的，交 `session.send` 以前照 `get_msg` 取回那一条（Telegram 照收的时候记下的），照合并转发里一条的写法写进场所的格的 `quoted`（「群消息」第 6 条） |
| `crates/miyu-im/src/core/route/fetching.rs`（O-33） | `fetch_media` 的那一头：读参数、数一轮几次、核对那一条在不在这个会话里（O-35，纯逻辑）；找到会话发到哪，另起任务 `get_msg` 认段、取、图存成 blob 交回图片块，视频、文件写进 `qq-files/` 回路径（「平台工具（二）」第 4 到 7 条） |
| `crates/miyu-im/src/core/blobs.rs`（O-33） | 取来的字节经 `blob.open`、`blob.write`、`blob.close` 分块存成 blob（「平台工具（二）」第 3、4 条） |
| `crates/miyu-im/src/media.rs`（O-33） | 取到手、存下来：照 url、本机路径、base64 的先后拿字节（url 经 `miyu-http`；I-96 起不是本机回环的过核心的地址闸、自己跟跳转最多 3 跳、每一跳重新过闸、不走代理的钉解析好的地址，`media/guarded.rs`，审查 I2-3）；视频、文件存进工作区的 `qq-files/`：洗文件名、先写临时文件再改名、不跟链接走（「平台工具（二）」第 5 条） |
| `crates/miyu-im-onebot/src/onebot/media.rs`（O-33） | 取东西的 OneBot 动作：`get_msg`、`get_image`、`get_file` 的参数，回应里东西在哪（「平台工具（二）」第 2 条） |
| `crates/miyu-im/src/core/route/quiet.rs`（O-26） | 这一轮不说话了的（纯逻辑）：推来的她的回复里有 `skip_reply` 的调用块的，记下这个会话这一轮；`turn.ended` 清掉（「提供者和不说话」第 3 条） |
| `crates/miyu-im/src/core/route/queue.rs`（O-25 中） | 出站队列（纯逻辑，钟由调的一方交进来）：每个场所一条先进先出的队（I-58 起照场所排：同一个群的主线、支线排一条，原来照会话），一次只交一段、NapCat 回了才交下一段（I-48：NapCat 并着办动作，挨着交的两段 QQ 上可能后交的先到），排着的过期没有，门开着的照先后交出来；下一次该醒的时刻（最早的过期、禁言到期）；禁言到什么时候（此刻加秒数）；NapCat 的回应算成功还是失败、为什么（「出站队列」） |
| `crates/miyu-im/src/core/route/sending.rs`（O-25 中） | 出站队列的那一头：入队先记 `ext.im.venues.queued`、拿到序号，门开着（没被禁言、号连着）的照先后放进写队列、回应交给别的任务等；结局照放进写队列的先后交回来，群里她的话记 `venue.delivered`、群里的回执交 `receipt.rs` 撤，失败的记 `ext.im.venues.failed`，她的话失败了经 `session.note` 退信（O-25 下，「退信」）；连上了、解禁了、定时醒了把排着的再看一遍（「出站队列」） |
| `crates/miyu-im/src/core/route/sending/bounce.rs`（I-26） | 退信：没成的一段记 `ext.im.venues.failed`，她的话经 `session.note` 退一块 `undelivered`；一句话拆成的几段一起过期的只退一块（「退信」第 2 条）。从 `sending.rs` 挪出来 |
| `crates/miyu-im/src/core/route/muted.rs`（O-25 中） | 她被禁言、解禁：记 `ext.im.venues.muted {until}`、`unmuted`，收进投影，排着的再看一遍（「出站队列」第 7 条） |
| `crates/miyu-im/src/core/route/outbound.rs`（O-25 上） | 出站（纯逻辑）：她的一条话过群聊内核的出站链，群里的情形照投影填，私聊的照桥这一轮自己入队了的（`Spoken`，O-25 中改成入队时记）；过了的照 `split` 拆段（O-47 起不转纯文本），交出几段和第一段带的引用、@；丢了的原因写成什么（第 9 条） |
| `crates/miyu-im/src/core/route/receipt.rs`（O-25 上） | 命令回执：入队（O-25 中）；群里的 NapCat 回了编号，`receipt_recall_seconds` 秒后经那时的连接 `delete_msg` 撤回，撤不成的记一行（「斜杠命令」第 7 条） |
| `crates/miyu-im/src/core/route/reaction.rs`（O-25 下） | 贴表情：判下来要回、主触发是冲她来或续聊的群消息，`session.respond` 成了以后在她要回的那一条上贴；记着贴着的几条各进了哪一轮，推来的 `venue.delivered`、`turn.ended` 发摘的信号；一条一个另起的任务：贴、等信号或到时候、摘，只摘一次（「贴表情」） |
| `crates/miyu-im/src/core/route/applied.rs`（O-22） | 场所规则套到这一条上：`venue.session` 带的人格、预设、工作区，`managers` 认的身份，`show_ids`，此刻睡没睡；O-23 多进站链要的 `rate`、`sleep`、`allow`、`keywords` 和此刻（本机的钟、时区） |
| `crates/miyu-im/src/core/route/fields.rs`（O-22） | `session.send` 的 `venue` 格：照核心的写法洗名字、编号（「群消息」第 6 条） |
| `crates/miyu-im/src/core/route/recall.rs`（O-22） | 撤回记 `venue.recalled`（「撤回」） |
| `crates/miyu-im/src/core/route/request.rs`（O-27） | 好友请求：白名单成员的另起任务经那个机器人号的连接 `set_friend_add_request` 同意，别的记一行、放着；群邀请记一行（「好友请求」） |
| `crates/miyu-im/src/core/route/command.rs`（O-19） | 斜杠命令：`/` 开头的先交 `command.run`，回执、被拒的那一句发回去（群里的发回群里，O-22；交 `receipt.rs`，群里的过几秒撤回，O-25 上），认不出的交回去照普通的话发（「斜杠命令」） |
| `crates/miyu-im/src/rules.rs`（O-21） | 场所规则和出厂数据（「场所规则和出厂数据」）：出厂的起来时读一次、查一次（`Factory`）；系统的照群聊内核读好、和出厂的、配置项那一层合起来（`load`、`Loaded`，O-41），套到场所上（`Loaded::at`）；什么时候重读（`Venues`：隔一阵看一眼系统的两处变没变，变了整份重读，问题记运行日志；推来群的配置项变了当场重读，`Venues::configure`，O-41） |
| `crates/miyu-im/src/rules/judge.rs`（O-23 下） | 读判官的说明：`im/data/judge/` 的十三份，交 `JudgeTexts::new` 查（「场所规则和出厂数据」第 2 条） |
| `crates/miyu-im/src/rules/facts.rs`（O-25 下） | 读给她看的事实的模板：`im/data/facts/undelivered.txt`，`Template::parse` 读、字段只认 `why`、`detail`、`text`（「退信」第 3 条，「场所规则和出厂数据」第 2 条）；O-36 多读 `another-line.txt`，字段只认 `msgs`（I-21 改，原来 `msg`、`aim`；「群里怎么叫她」第 7 条） |
| `crates/miyu-im/src/rules/tools.rs`（O-26） | 桥的工具（I-83：驱动交的每件名字要以 `<平台>_` 开头，核心照前缀只给那个平台的场所；不是的、几个驱动撞名的起不来）：答得了哪几件（名字、`access`、`venues`），说明照`im/data/tools/<名字>.json` 经 `miyu_tool::load::spec_in` 读，答的话照 `im/data/tool-results/` 的两句经 `miyu_tool::load::text_in` 读（施工 S-6 上：给的是包文件夹的 `data/`）、查过字段；`provide` 的参数，`tool.call` 的结果（「提供者和不说话」，「场所规则和出厂数据」第 2 条） |
| `crates/miyu-im/src/rules/files.rs`（O-21） | 读文件：照配置文件的读法读一份（`miyu_store::config_file::read`），读不了的变成群聊内核的 `Problem`；列出 `venues.d/` 里的规则文件；系统的两处这一刻的样子（文件列表、修改时刻、大小） |
| `crates/miyu-im/src/rules/cards.rs`（O-58 上） | 卡片那一层：卡片的样子（`Cards`），一张卡拼成一份规则文件 `70-card-*.toml`（来处 `Source::Settings`），文件名认得回是哪张卡（`Card::parse`，I-80 挪进 `cards/card.rs`、带平台）；`cards/store.rs` 存在 `state/packages/im/cards.json`，`cards/defaults.rs` 说卡片每一格的默认值（「场所卡片」） |
| `crates/miyu-im/src/core/route/cards.rs`（O-58 上） | 后台页的 `cards.get`、`cards.save`：读的一头照推送交到跟核心的那一头答（「场所卡片」第 4、5 条） |
| `crates/miyu-im/src/core/route/strangers.rs`（O-60） | 陌生人的私聊照「其他私聊」卡过进站链，开过的回合记在内存里（「陌生人的私聊」）；认陌生人在 `private.rs` |
| `crates/miyu-im/src/rules/configured.rs`（O-41） | 配置项那一层：群的五项配置（O-58 上从七项减成三项，O-58 补二多去句号，I-26 多模拟真人一条分多条发送）（`Configured`，握手交来的、推来的照换）拼成一份规则文件 `60-settings.toml`（来处 `Source::Settings`），第几条规则是哪一项（`key_of`）（「场所规则和出厂数据」第 8 条） |
| `crates/miyu-im/src/venue.rs`（O-21） | `venue show <场所>`：照 `rules.rs` 读同样的文件，配置项那一层向核心要（`configured`，O-41），一项一行印值和来处，问题印在后面 |
| `crates/miyu-im/src/texts.rs` | 说给人听的字：挑哪一句、换进什么字段，核心那一份照 `Human::load` 读、桥的这一份照 `Human::with_dir` 从包文件夹的 `data/` 补读（「给人看的字」，施工 S-6 上）；O-23 多发进群里的限流提示 |
| `crates/miyu-im/src/rules/names.rs`（施工 S-6 上） | 桥的工具给人看的名字：照包文件夹 `data/human/<语言>.json` 的 `tools.<名字>.name` 读，`provide` 时每件带 `display_name`（「提供者和不说话」第 4 条） |
| `crates/miyu-im/src/package.rs`（施工 S-6 上） | 桥自己的包文件夹：照核心交来的 `MIYU_APP_DIR`（过渡期间认旧名字 `MIYU_PACKAGE_DIR`，I-122），没设、空的照资源目录的 `packages/im/`；出厂数据、给模型看的字、给人看的字都在它的 `data/` 里 |
| `im/data/bridge.json` | 桥自己的数：认的路径、调用等多久、两个队列多长、接不了连接歇多久、握手等多久和 `logs -f` 隔多久看一次（O-18）、隔多久看一次系统的场所规则变没变（O-21）、群成员的名字记多久（O-22）、判官全局最多同时问几个、排队等多久（O-23 下）、判官带的人格原文记多久（O-23 补）、群里的命令回执几秒后撤回（O-25 上）、出站排着的多久过期（O-25 中）、贴的表情和多久摘（O-25 下）、冲她来的那条带几张图、一轮取几次、取一次等多久（O-33）（「对外的样子」） |
| `im/data/venues.d/`、`defaults.toml`、`moderation.txt` | 出厂的场所规则、出厂参数、违规词表（写法、内容在 `chat.md` 第一条、第八条、第二条）；O-21 起桥读它们（「场所规则和出厂数据」） |
| `im/data/facts/undelivered.txt`（O-25 下） | 退信那一块事实的模板（给模型看的字，登记在 `docs/ledger.md`；「退信」第 3 条） |
| `im/data/facts/style-note.txt`（I-139、I-140） | 「这个会话的说话方式」那一块事实的外壳（给模型看的字，登记在 `docs/ledger.md`），字段 `text` 是卡片 `style_note` 写的那段：写了的群每开一轮、并进一轮都带，排第一块；没写的不带（`lanes.rs` 的 `respond`） |
| `im/data/facts/another-line.txt`（O-36，I-21 改字） | 「你只回这几条」那一块事实的模板（给模型看的字，登记在 `docs/ledger.md`；「群里怎么叫她」第 7 条） |
| `im/data/tools/fetch_media.json`，`tool-results/` 里 `saved`、`not-found`、`no-item`、`not-fetchable`、`unfetched`、`not-saved` 六句（O-33；`too-many` I-254 去掉） | `fetch_media` 的说明和答的话（给模型看的字，登记在 `docs/ledger.md`；说明同一份预算；「平台工具（二）」第 1、6 条） |
| `im/data/tools/recall.json`、`mute.json`、`poke.json`，`tool-results/` 里成了、不做的十三句（O-31） | 平台工具（一）的说明和答的话（给模型看的字，登记在 `docs/ledger.md`；说明同 `skip_reply` 一份预算；「平台工具（一）」第 1、5 条） |
| `im/data/tools/skip_reply.json`、`tool-results/skipped.txt`、`tool-results/unknown.txt`（O-26） | 桥的工具说明和答的两句（给模型看的字，登记在 `docs/ledger.md`；说明照字节守预算，`10-自带软件.md` 第九节；「提供者和不说话」） |
| `crates/miyu-im/src/toolset/human.rs`、`im/human/{en,zh,ja}.json`（I-344） | 工具结果里给人看的那一句（核心 PK-H1）：答模型的那一句到给人看的那一句的表、模板；不给模型，不登记在 `docs/ledger.md`（「`tool.call` 照 `params.tool` 答」那一条的 `human`） |
| `im/data/human/{zh,en,ja}.json` | 桥说给人听的字（「给人看的字」；O-16 起桥自己的网页的 `web/` 那几句随 O-28 下删掉）；`tools` 是桥的工具的显示名（O-26，「提供者和不说话」第 4 条） |
| `xtask/src/order.rs`、`order/listing.rs`、`order/verify.rs`，`crates/miyu-im-app/tests/support/traced.rs`（LW-IM-8） | 排函数：`cargo xtask order`（Linux x86_64，要 `qemu-x86_64`、`nm`）先编 release 的集成测试，照五段（群聊；取图和文件；页面；Telegram；管理和看一眼）跑那几组测试，测试程序旁边的 `miyu-im` 换成一个小脚本，`serve` 经 QEMU 用户态模拟器带 `-d page,in_asm` 跑，只有桥在模拟器里、清单里只有它自己的函数；日志照 `nm` 换成函数，头一段照第一次执行的先后，后面每段只把新见到的接在后面；写进 `target/order/miyu-im.txt`，带 `MIYU_IM_LINK_ORDER` 重链 `target/release/miyu-im`，照核心的九成线核对（清单里的函数九成以上落在代码段开头 1.25 倍以内）。一段一份日志都没录到、模拟器没装、排不上都报错退出；段里个别测试没过只打一句。`build.rs` 认 `MIYU_IM_LINK_ORDER`：别的系统上设了的构建失败 |
| `.github/workflows/release.yml`、`ci.yml` 的 `order`（LW-IM-9） | 发版：im 在 Linux x86_64 上的那一份装 `qemu-user`、用 `cargo xtask order` 编出排过函数的程序（多十来分钟），失败就不发；macOS、Windows 照旧 `cargo build --release`。只验排函数、不打包的手动入口是 `ci.yml` 的 `order`（只在 workflow_dispatch 时跑，清单放进产物），不进每次推送都跑的门禁 |
| `xtask/src/ledger.rs` | 登记簿门禁豁免 `im/data/bridge.json` 这一份文件：是数据，不发给模型（O-16 另豁免的 `software/onebot/web/` 随 O-28 下去掉） |

### 一、骨架：终端管理员的私聊（施工 O-8）

**对外的样子**

配置（软件包清单的 `[settings]`，O-20 从核心挪过来；设置页在「软件包」那一页的「QQ 桥」组，名字、说明三种语言写在清单里。都只能写在系统配置，都当场生效：核心拉起桥时在握手的回应里交来最终值，变了推过来，桥照新的用，不用重启（第 1、2 条）。原来的 `im.web`（桥自己的网页的端口）随 O-28 下去掉，写了报不认识的键，不迁移（「施工时定的」第 170 条））：

| 键 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `im.qq.host` | 字，写一个 IP 地址 | `0.0.0.0` | NapCat 反连进来时听的地址（I-27，2026-10-22 项目主人定：照旧 Miyu 谁都能连，外人靠令牌挡；只给本机的写 `127.0.0.1`）；写的不是 IP 地址的照默认值；改了当场换（同端口） |
| `im.qq.listen` | 整数 1024 到 65535 | 8301 | NapCat 反连进来的端口，听 `im.qq.host` 那个地址；改了当场换（先开新的再换上，第 1 条，O-20） |
| `im.qq.token` | 密钥（`{ secret = … }` 或 `{ env = … }`） | 没有 | NapCat 连进来时出示的访问令牌；没设、取不到，桥照样起来，NapCat 连进来一律 401；设了、换了、删了不用重启（第 1、2 条，O-16 补二、O-20） |
| `im.whitelist`（O-17；O-27 以前叫 `im.trusted`，旧键不认） | 平台身份的列表（`["qq:20017"]`），元素是文字、最多 128 个字 | 没有 | 白名单成员：不写的当没有；在后台页的「白名单成员」页上整张写回；桥照它认白名单成员（O-23 起群里，O-27 起私聊、好友请求，「群里怎么叫她」第 3 条） |
| `im.sleep`（O-41） | 文字，最多 11 个字符 | 没有 | 睡觉时间，写法同规则的 `sleep`；群和私聊都算 |
| `im.keywords`（O-41） | 文字的列表，每个最多 64 个字符 | 没有 | 群里的触发词（规则的 `keywords`：以它开头的算冲她来） |
| `im.show_ids`（O-41） | 开关 | 关 | 她看得到发话人的 QQ 号（规则的 `show_ids`） |
| `im.recall_receipts`（O-47） | 文字的列表，最多 64 个 | `clear`、`clear-memory` | 群里这些命令成了的回执几秒后撤回（「斜杠命令」第 7 条）；写命令的正名，开头的 `/` 写了也认；推来 `null` 回到默认，换了记一行运行日志 `INFO recall receipts changed count=…`；私聊的不撤 |

群的三项（O-41，2026-10-17 项目主人定：做成配置项，网页、终端的设置页照清单画，两个头不另写界面；O-58 上群白名单、白名单以外的群、两档限流挪进后台页的场所卡片，白名单以外的群出厂不接话，「场所卡片」）由桥拼成一份规则，排在出厂、系统中间（「场所规则和出厂数据」第 8 条）：某一个群的特例照旧写规则文件。

桥自己的数在资源目录的 `packages/im/data/bridge.json`，不进配置清单（照网页软件的 `web.json`）：

| 格 | 出厂 | 说明 |
|---|---|---|
| `paths` | `["/onebot/v11/ws", "/ws"]` | NapCat 连得进来的路径（第 2 条） |
| `call_timeout_seconds` | 10 | 一次 OneBot 调用等回应最多几秒（第 4 条） |
| `send_media_seconds` | 30 | 发图、传文件、合并转发等 NapCat 回应最多几秒（I-129）：NapCat 先把东西传上 QQ 才回，偶尔过了一次调用的时限，东西其实到了；不超过 `queue_expire_seconds` |
| `upload_seconds` | 3600 | `qq_send_file` 传文件等 NapCat 回应最多几秒（I-130）：大文件要传好几分钟，另起任务等，不挡别的 |
| `write_queue` | 64 | 往一条 NapCat 的连接写，最多攒几帧没写出去；满了写的一方等着。至少 1 |
| `inbound_queue` | 256 | 读出来的消息、撤回（O-22 起群的也算）最多攒几条没交给跟核心的那一头；满了各连接的转交任务等着（I-95 以前是读 NapCat 的那一头等着）。至少 1 |
| `connection_events` | 1024 | 一条 NapCat 的连接读到的事件最多攒几条没转交（施工 I-95，发布前审查 I2-2）：读的循环把事件放进这条连接自己的缓冲就接着读，回应读到当场交给在等的调用；缓冲满了的丢掉、记一行 `event dropped, im busy`；号认出来那一件一定交到。至少 1 |
| `accept_retry_millis` | 100 | 接不了 TCP 连接（打开的文件太多这类）时歇几毫秒再接，不空转 |
| `handshake_seconds` | 10 | NapCat 的端口上一条连接连进来以后最多等几秒读完请求头，读不完的关掉（施工 I-94，发布前审查 I2-1）。至少 1 |
| `pending_connections` | 64 | NapCat 的端口上还没过令牌（没升级）的连接最多同时几条，多的当场关掉、记一行；回了 401、404、400 的带 `Connection: close` 回完就关（施工 I-94）。至少 1 |
| `pending_per_source` | 8 | 同上，一个来源地址最多同时几条：一台机器开不满所有名额，NapCat 断过一次照样连得回来（施工 I-107，发布前审查 I4-1）。至少 1 |
| `hello_seconds` | 10 | 跟核心握手，最多等几秒回应；等不到的（从终端跑起来的）说 `failure/not-spawned`、退出码 1（第 1 条，O-18） |
| `follow_millis` | 500 | `logs -f` 隔几毫秒看一次运行日志长了没有（O-18） |
| `rules_check_millis` | 1000 | 要用场所规则时，隔几毫秒才看一眼系统的两处变没变（O-21，「场所规则和出厂数据」第 3 条） |
| `member_names_seconds` | 600 | 群成员的名字记几秒（O-22，「群消息」第 5 条） |
| `judge_concurrency` | 4 | 判官全局最多同时问几个（O-23 下，「群里怎么叫她」第 12 条；18 第七节）。至少 1 |
| `judge_queue_seconds` | 15 | 名额满了，问判官的排队最多等几秒，等不到的当判不了（O-23 下，同上） |
| `judge_persona_seconds` | 60 | 判官带的人格原文读到以后记几秒，这段时间里同一个人格不再读（O-23 补，「群里怎么叫她」第 12 条第 3 款） |
| `receipt_recall_seconds` | 3 | 群里的命令回执发出去几秒后撤回（O-25 上，「斜杠命令」第 7 条；18 第十节）。0 是 NapCat 回了就撤 |
| `queue_expire_seconds` | 60 | 出站排着的（她被禁言、机器人号没连着）入队以后过几秒还没交出去的作废，记 `failed`（O-25 中，「出站队列」第 5 条）。至少 1 |
| `reaction_emoji` | `"289"` | 群里判过要回的那一条上贴哪个表情：QQ 表情的编号，写成字（O-25 下，「贴表情」第 2 条；18 第七节） |
| `reaction_seconds` | 600 | 贴了以后过几秒她还没回、这一轮还没完的，摘掉（O-25 下，「贴表情」第 3 条）。0 是贴了就摘 |
| `binding_seconds` | 60 | 平台身份是不是终端管理员（核心的 `venue.binding`）问到了记几秒（O-31，「平台工具（一）」第 3 条）：终端管理员改了对应表，桥最多晚这么久照新的认。0 是每次都问 |
| `image_max_mb` | 20 | 一张图最多多少 MB（I-23，2026-10-22 项目主人定）：冲她来的那条自动取的、`fetch_media` 取的、头像都照它；0 是不设上限。视频、文件不管 |
| `fetch_seconds` | 120 | `fetch_media` 等 NapCat 回 `get_image`、`get_file`，下载，各最多几秒（O-33）：大的视频 NapCat 要先下完才回 |
| `forward_depth` | 8 | 合并转发最多套几层（O-34；I-234 起三层，I-255 起八层，同核心 O-34 补，只为防栈）：消息里的是第一层，再深的只留占位。一条消息几个转发、一个转发几条、每条多长不设限（I-253，2026-11-19 项目主人定：原来 4 个、20 条、500 字，AI 看转发看到一半就没了），只照连接上一行 1 MiB 放（I-255） |
| `hook_millis`（O-43 中） | 1500 | 问挂接点的包（`chat.hook.inbound`）每一次最多等几毫秒，等不到的照「没意见」算（「挂接点」） |
| `group_info_seconds`（O-49） | 3600 | 群名问到了隔几秒再问（「群名」第 1 条）：群改了名又没收到通知的，她最多晚这么久知道；0 是每条消息都问 |
| `mute_window_seconds`（O-50） | 300 | 她被禁言以后几秒以内来的消息照常判、判了要回的排着，解禁以后回（「禁言」第 3 条）；更晚的只记下。0 是一条都不排 |
| `mute_replies`（O-50） | 3 | 解禁以后最多回几条排着的（「禁言」第 4 条），多的丢掉。0 是一条都不回 |
| `glance_seconds`（I-89，I-143 改） | 420 | 时不时看一眼没定下一次时隔几秒再看（施工 I-143 起 7 分钟，项目主人 11-05；原来 1500 秒，设计 05 第一节第 2 条的 25 分钟）。至少 1 |
| `glance_minute_seconds`（I-90） | 60 | 她用 `qq_glance` 定的一分钟按几秒算：回放旧群、把时间压短量花费时改小（同 `glance_seconds` 一起按倍数缩）。至少 1 |
| `avatar_user_url`、`avatar_group_url`（O-54） | QQ 的头像地址 | 一个人、一个群的头像从哪下（「头像和群成员」第 1 条）：`{id}` 换成号 |
| `members_shown`（O-54） | 30 | 查群成员一次最多列几个，多的只说一共几个 |
| `settle_millis`（LW-IM-1） | 2000 | 跟核心的管道上最后一行过去几毫秒算安静下来，安静下来把堆里空着的还给系统（同核心的 `settle`） |
| `worker_threads`（LW-IM-2） | 2 | tokio 开几条工作线程：桥基本都在等 IO，原来照核数开（12 核的机器上 12 条）。至少 1；程序起运行时以前读，读不了的照 tokio 的默认，`serve` 再读时照「出错」退出 |
| `window_hours`、`window_floor`（LW-IM-7） | 25、500 | 群的投影只留最近几小时的人话和回合、人话至少留最近几条（`projection/window.rs`）。`window_hours` 不能比配置里最长的窗口（限流的时长、复读、续聊、刚说过话、顶替的窗口，都不超过一天，群聊内核的 `LONGEST_WINDOW`）短，`window_floor` 不能少于看一眼一轮最多交的条数（64）；不合的起不来（「出错」） |

多一格、少一格、队列写 0、判官的并发写 0、排着的过期写 0、读不了：起不来（「出错」）。

命令（O-18，18 第三节 Q17）：`miyu im …` 经核心的子命令转交（9-2，`packages.md`「怎么走」第 5 条）到 `miyu` 旁边的 `miyu-im …`，直接跑 `miyu-im …` 也一样。

| 命令 | 做什么 |
|---|---|
| `start` | 调 `extension.start`（I-289，核心 EX-9）：抹掉叫停的记号、核心拉起桥；还没开过的（核心拒 `extension_off`，手动开启的包装好是关着的）改调 `extension.enable` 打开开关，以后核心每次起来都拉起它。说 `control/started`，再照回应说它这时的样子（同 `status` 的第一句），末尾接一句设置和状态在网页里（`status/page`，O-28 补） |
| `stop` | 调 `extension.stop`（I-289，核心 EX-9，12-03 项目主人定「停止进程和禁用是两回事」）：只停进程，开关照旧开着，`miyu im` 这个命令还在；核心请桥退出、等它退出，这次核心运行里不再拉起，核心重启以后照开关拉起。停用包是 `miyu pkg disable im`。不认 `extension.stop` 的旧核心（`unknown_method`，rc.10 和更早）照原来的 `extension.disable` 办，`start` 同样回到 `extension.enable`（I-291）。说 `control/stopped` |
| `restart` | 调 `extension.restart`：核心请桥退出、重新拉起，连续失败从零数。说 `control/restarted`，再照回应说它这时的样子。关着的核心拒绝（`extension_off`） |
| `status` | 调 `extension.status`，取 `onebot` 那一个说：关着、人叫停的（`stopped` 且 `reason` 是 `requested`，同关着说「未运行」，I-289）、正在起来、在跑（进程号）、退避中（几秒后再拉起、连续失败几次）、停下了（原因，带标准错误的最后几行）。在跑的、状态文件的进程号和它对得上的，再说 NapCat 连没连上、哪个实现和版本、机器人的号、NapCat 那边的地址（「状态文件」）。末尾一律接一句设置和状态在网页里、用 `miyu im web` 打开（`status/page`，O-28 下起，O-28 补改成跟在末尾、关着停下的也说）。几个场所、出站队列积压几条随后面的步子 |
| `web`（O-28 补） | 打开网页软件里接入通讯平台 的后台页：跑 `miyu-im` 真实位置旁边的 `miyu`（Windows 上 `miyu.exe`；`miyu im …` 本来就是 `miyu` 转给旁边的 `miyu-im`，`packages.md`「怎么走」第 5 条），参数 `web --package im`（`package-pages.md`「终端」第 2 条），标准输入输出照原样接着，等它退出，输出、退出码照 `miyu web` 的。不带别的参数（多带的是用法不对） |
| `logs [-f]` | 印运行日志（日志目录里的 `miyu-im.log`）；标准错误那一份（日志目录里核心记的 `stderr`）有内容的，先印它、再印运行日志，各带一行标题。`-f`：印完接着跟运行日志，每 `follow_millis` 看一次，文件变短了（换了一份）从头读，Ctrl+C 停 |
| `venue show <场所>`（O-21） | 一个场所每一项的值和来处，像 `udevadm info`（18 第四节「看和改」）：场所编号写成 `qq:<机器人号>:group:<群号>`、`qq:<机器人号>:private:<号>`（I-81），不带机器人号的老写法也认（规则不看机器人号）。照系统的语言说；读的文件和桥一样，配置项那一层向核心要（O-41：核心没在跑就拉起，「场所规则和出厂数据」第 7、8 条） |
| `records import <文件>`（I-127） | 把一份中立写法的 JSON Lines 导进 im 的聊天记录库（设计 04 第四节）：整份先查，有一行不对整份不导、标准错误上说第几行哪里不对，退出码 1；导成的说导了几条消息、几件群事件、几条判断，跳过的（库里已经有的、编号被别的消息占了的）另说一句，退出码 0。重导、和库里的重叠不多出来 |
| `serve` | 只由核心拉起（`extensions.md`）：标准输入输出是协议，说给人听的在标准错误上。从终端跑起来，照协议发握手、等回应，`hello_seconds` 内等不到就说 `failure/not-spawned`、退出码 1 |
| `-h`、`--help` | 用法印在标准输出上，退出码 0（`miyu help onebot` 转成 `--help`，9-2） |

`start`、`stop`、`restart`、`status` 照终端的样子连核心（出示本机令牌，没在跑就拉起，`miyu_webserve::open::Core`，和网页软件同一个，「施工时定的」第 166 条），握手以后照核心回的语言说。说的印在标准输出上，退出码 0；连不上核心（`failure/core`）、核心拒绝（照核心的原话）、核心那边没有 `onebot` 这个包（`status/missing`）印在标准错误上，退出码 1。`web` 不连核心、不读数据根（这些 `miyu web` 自己做），照系统的语言说：`miyu` 退出码放不进一个字节的、被信号停下的算 1；`miyu` 跑不了（不在、不让跑）的在标准错误上说 `web/no-miyu`（带路径和系统说的原因），退出码 1。`logs` 不连核心：日志印在标准输出上（原样的字节），还没有运行日志的在标准错误上说 `logs/none`。`venue show` 也不连核心：印在标准输出上，退出码 0（读文件时发现了问题也是 0：问题是印出来的一部分）；场所编号认不出的在标准错误上说 `venue/bad-venue`，退出码 2；出厂的数据有问题的在标准错误上说 `failure/factory` 和每一条问题，退出码 1。

**软件包清单**（O-18，`im/package.toml`，照 `packages.md`；O-27 照出厂的那一份改对：名字「接入通讯平台」、`[connection]`、`[features.qq]` 随 F 线，`trusted` 改名 `whitelist`）：

```toml
[package]
protocol = [1, 1]
name = { en = "Connect Messaging", zh = "接入通讯平台", ja = "メッセージング接続" }
summary = { en = "Connect the AI to messaging platforms such as QQ, WeChat and Telegram", zh = "把 AI 接入通讯平台，例如 QQ、微信、Telegram 等", ja = "AI を QQ、WeChat、Telegram などのメッセージングプラットフォームにつなぐ" }
icon = "message-circle"

[command]
name = "im"
program = "miyu-im"
about = { en = "Start, stop and look at Connect Messaging", zh = "开、关、查看接入通讯平台", ja = "メッセージング接続を起動・停止・確認する" }

[process]
args = ["serve"]
start = "manual"
capabilities = ["tools", "sessions.drive", "act_for_external", "events.read", "events.write", "network"]

[connection]
platform = "qq"

[features.im-chat]
name = { en = "Chat actions", zh = "聊天动作", ja = "チャット操作" }
tools = ["qq_send", "qq_mention", "qq_quote", "qq_react", "qq_poke", "qq_recall", "qq_skip_reply", "qq_set_card"]

[features.im-lookup]
name = { en = "Lookups", zh = "查询信息", ja = "情報の照会" }
tools = ["qq_chat_history", "qq_fetch_media", "qq_avatar", "qq_members", "qq_notices", "qq_group_files", "qq_contacts", "qq_activity_ranking"]

[features.im-admin]
name = { en = "Group admin", zh = "群管理", ja = "グループ管理" }
tools = ["qq_mute", "qq_kick", "qq_unblock", "qq_moderation_log"]

[page]
dir = "page"

[settings.listen]
type = "int"
min = 1024
max = 65535
default = 8301
layers = ["system"]
applies = "now"
name = { … }
description = { … }

[settings.token]
type = "secret"
layers = ["system"]
applies = "now"
name = { … }
description = { … }

[settings.whitelist]
type = "list"
element = "text"
max = 128
layers = ["system"]
applies = "now"
name = { … }
description = { … }
```

不写 `[check]`：随 `miyu im check` 那一步。`capabilities` 随 9-4（下上）；O-23 多 `events.write`：桥记 `ext.im.*`、`venue.*`（`events.append`，`05-内核接口.md` 第三节）；O-26 多 `tools`：桥经 `provide` 给工具目录提供工具（`skip_reply`，05 第三节那张能力表的「提供工具」，「提供者和不说话」第 1 条），I-91 起照后果分三个功能 `im-chat`（聊天动作）、`im-lookup`（查询信息）、`im-admin`（群管理），每件工具列在其中一个里（施工 T-2：写了几个功能的，哪个都没列的工具整批不收；`src/tools/tests.rs` 核对驱动交的每件恰好归一个）。O-28 上多 `[package] icon`（Lucide 的 `message-circle`）、`[page] dir = "page"`：后台页（「后台页」第 1 条，`package-pages.md`「清单多的几格」）。不写 `system_account`（I-71，核心 SU-4 中：包不再各有一个账号，写了的整份清单不收）：场所会话都在主人名下，群、陌生人私聊、白名单成员私聊的关在沙盒里，核心照 `[connection] platform` 认它是平台桥。出厂的包算批过的，不用人批（`extensions.md`「能力」第 3 条）。`[settings]` 三项（O-20 挪过来四项，照核心原来替桥声明的那一份，O-8 的 `OnebotSettings`；O-28 下去掉 `web`）：类型、默认值、层一样；生效时机都是 `now`（端口原来是 `head_start`：推送来了桥当场换，「施工时定的」第 40 条）；设置页在头的「接入」页（施工 F-4，设计 30 第三节）。名字、说明（`name`、`description`，三种语言写在清单里，不进 `core/human`；F-4 补改了名字、说明的写法，O-27 改了 `whitelist` 的说明）：

| 键 | 中文 | 英文 | 日文 |
|---|---|---|---|
| `host` 名字（I-27） | 监听地址 | Listen address | 待ち受けアドレス |
| 说明 | NapCat 反向 WebSocket 连进来的地址。0.0.0.0 是别的机器、Docker 里的也能连，外人靠令牌挡；127.0.0.1 是只收本机的。 | The address NapCat's reverse WebSocket connects to. 0.0.0.0 accepts other machines and Docker too, and the token keeps strangers out. 127.0.0.1 accepts only this machine. | NapCat のリバース WebSocket が接続してくるアドレスです。0.0.0.0 はほかのマシンや Docker からも受け付け、部外者はトークンで防ぎます。127.0.0.1 はこのマシンからだけ受け付けます。 |
| `listen` 名字 | 端口 | Port | ポート |
| 说明 | NapCat 反向 WebSocket 连进来的端口。NapCat 在这台机器上的，那边的地址填 ws://127.0.0.1:<端口>/ws；在别的机器上的，填这台机器的地址。 | The port NapCat's reverse WebSocket connects to. With NapCat on this machine use ws://127.0.0.1:<port>/ws; on another machine use this machine's address. | NapCat のリバース WebSocket が接続してくるポートです。NapCat がこのマシンにあるなら ws://127.0.0.1:<ポート>/ws、ほかのマシンにあるならこのマシンのアドレスを使います。 |
| `token` 名字 | 令牌 | Token | トークン |
| 说明 | NapCat 连进来时要出示的访问令牌，NapCat 那边填同一个。没设的，NapCat 连进来会被拒；在接入通讯平台的网页上能生成一个。 | The access token NapCat shows when it connects; set the same one in NapCat. Without it NapCat is refused; you can generate one on Connect Messaging web page. | NapCat が接続するときに示すアクセストークンです。NapCat 側にも同じものを設定します。未設定だと NapCat の接続は拒否されます。メッセージング接続の Web ページで生成できます。 |
| `whitelist` 名字 | 白名单成员 | Whitelist | ホワイトリスト |
| 说明 | 能私聊 AI、加 AI 好友自动通过、不受限流和睡觉影响、群里冲 AI 来的直接回的人。每一项写 qq:QQ号，例如 qq:20017。 | People who can chat with the AI in private, whose friend requests are accepted, who are not rate-limited or held off while the AI sleeps, and who get a direct reply when they address the AI in groups. Write each as qq:<QQ number>, for example qq:20017. | 個人チャットで話せて、友だち申請が自動で通り、回数制限も睡眠時間もかからず、グループで AI に向けた発言にはそのまま返事をもらえる人です。一つずつ qq:QQ番号 で書きます。例：qq:20017。 |

**状态文件**（O-18）：桥把这一刻的样子写进 im 的状态目录里的 `status.json`（「状态目录」照核心给的 `MIYU_STATE_DIR`，过渡期间认旧名字 `MIYU_PACKAGE_STATE`，没给的照核心的门面 `DataRoot::package_state` 算同一处，I-121；不照相对路径）：

```json
{"pid": 12345, "listen": 8301, "napcat": {"connected": true, "self_id": "30003", "implementation": "NapCat.Onebot", "version": "4.8.2"}}
```

- `pid`：桥的进程号；`listen`：实际听的 NapCat 端口（推送换过的照换过的；O-28 下去掉了网页的 `web`）；`napcat`：和后台页的 `status` 一样（连着的号里最小的那一个，问到了是哪个实现的才带 `implementation`、`version`；没连着的只有 `connected: false`）；`misread`：没认出来的配置项的键（O-41 补），空的不带，推来的配置让它变了的重写一次。
- `drivers`（I-70 中上，2026-10-28 项目主人拍板）：挂着的每个驱动一格，键是平台名，值同顶上的样子（这个驱动的 `napcat` 和它报的几格），例如 `{"qq": {"napcat": {"connected": false}, "listen": 8301, "token": "set"}}`。顶上那几格（`napcat`、`listen` 这些驱动报的）照旧是第一个驱动的：`miyu im status`（`control.rs`）、后台页不用改；别的驱动报的不到顶上。
- 什么时候写：端口听上以后写一次；NapCat 连上、断开、认出号、问到是哪个实现，换了端口（推送来的），照这一刻的再写。和磁盘上一样的不写；先写旁边的临时文件再改名盖上（`miyu_store::generated::write`），读的人看不到写了一半的。写不进记一行 `WARN status not written`，桥照跑。
- 桥退出不删它：`status` 只在 `extension.status` 说在跑、进程号和文件里的一样时才用它，旧的、上一个进程的、读不懂的都不用。

NapCat 那边要配成「反向 WebSocket」（NapCat 的网络配置里叫「WebSocket 客户端」），地址 `ws://127.0.0.1:<im.qq.listen>/ws`（NapCat 在别的机器、Docker 里的把 `127.0.0.1` 换成这台机器的地址，`im.qq.host` 要是 `0.0.0.0` 或那个地址，I-27；`/onebot/v11/ws` 也认，后台页上写短的那个，O-16 补二），访问令牌和 `im.qq.token` 一样，消息格式选数组（字符串格式也认，第 6 条）。

**怎么走**

1. **起来**（O-18，O-20 改）：由核心拉起（`extensions.md`「怎么走」第 1 条：工作目录是 im 的状态目录，环境里的 `MIYU_HOME`、`MIYU_RESOURCES` 是核心正在用的那两个，`MIYU_APP_DIR`（旧名字 `MIYU_PACKAGE_DIR`）是这个包的文件夹（施工 S-6 上，I-122），`MIYU_STATE_DIR`、`MIYU_LOG_DIR`、`MIYU_CONFIG_DIR` 是状态目录、日志目录、配置目录，标准错误接到日志目录里的 `stderr`，I-121）。找资源目录、包文件夹（照 `MIYU_APP_DIR`、旧名字 `MIYU_PACKAGE_DIR`，没设的照资源目录的 `packages/im/`，施工 S-6 上）、读给人看的字（照系统的语言）；读包文件夹的 `data/bridge.json` 和包文件夹里自己的清单（`package.toml`）的 `[settings]` 里 NapCat 端口的默认值（O-20）。握手以前不读配置、不说话（O-20）：起不来的（资源目录、给人看的字、`bridge.json`、清单读不进来）照系统的语言说一句、退出码 1；运行日志装不上的那一句等握手以后照握手回的语言说（握手不成的，说握手不成那一句以前先说它）。经标准输入输出跟核心握手：照头的样子，`head.kind = "im"`，不带凭据（核心亲手给的管道，`protocol.md`「握手」第 3 条）。`hello_seconds`（出厂 10 秒）内等不到回应的（从终端跑起来的）说 `failure/not-spawned`、退出码 1；被拒、握手时管道关了、回应没带 `language`（`protocol.md`「握手」说一定带，没带是协议不对），照连不上核心说、退出码 1。握手回了语言，以后说的都照它，端口被占那一句也是（O-20：O-19 时发现原来只在「听上了」那一刻换语言，端口被占那一句照的还是握手以前的语言）。标准输出只给协议，一行一条，桥别处不往上面写；说给人听的都在标准错误上，运行日志照旧写 `im.log`。握手回应的 `config`（`extensions.md`「配置」：这个包自己的键、最终值，密钥是真值，没设、取不到的那一键不放）取端口和令牌（O-20）：`im.qq.listen` 是 0 到 65535 的整数的照它（核心只收 1024 到 65535；0 是测试让系统挑），没有的、不是的照清单的默认值（出厂 8301，「施工时定的」第 38 条）；`im.qq.token` 是字的照它（去掉前后空白），没有的、空的就是没有令牌；`im.whitelist` 由跟核心的那一头读成白名单成员（O-23，「群里怎么叫她」第 3 条；推来的照样换；O-27 改名，`im.trusted` 不认），别的键不认（O-28 下起 `im.web` 也不认，交来了也不开第二个端口）。然后开 NapCat 的监听；端口被占了说清是哪个端口，退出码 1：核心不再重启（`config_error`），`miyu im status` 带出标准错误的最后几行。听上了写一次状态文件（「状态文件」）。令牌没设、引用的密钥或环境变量取不到：照样起来，端口照开，说完在哪等 NapCat 再说一句 `notice/no-token`（到网页的软件后台生成一个，填进 NapCat，几秒内就连上），运行日志记一行 `WARN no token yet`。NapCat 这时连进来一律 401；人在后台页上生成令牌以后，NapCat 下一次连就通，不用重启（第 2 条；18 第三节「还没配好就 `start`」，O-16 补、补二）。之后核心推 `extension.config`（`{"keys": {键: 新值或 null}}`，只放变了的键，不用订阅），桥照它换上手里的那一份（`current.rs`，O-20）：`null` 的当没有（端口照清单的默认值，令牌没了）；令牌换了、没了照第 2 条（这个端口照旧令牌连着的断开，AUD-2）；端口变了的另起一个任务当场换（`running/rebind.rs`：配置里写的和上一次照的比，变了的先开新的，开上了才交给 `serve` 换上、关旧的，状态文件跟着写；开不了的不换，旧的照旧开着，运行日志记一行 `WARN apply port in use port=…`，不再另试：人换一个再存，配置变了核心再推，「施工时定的」第 167 条；同时来的几次一个一个办，每次照这时手里最新的），已经连着的 NapCat 那一条不断。推来的值不进运行日志：令牌换了只记一行 `INFO token changed`，端口换了记 `INFO applied listen=…`。
2. **连进来**：只认 `bridge.json` 的 `paths`（出厂 `/onebot/v11/ws` 和 `/ws` 两个），别的 404。令牌照 `Authorization: Bearer <令牌>`、`Authorization: Token <令牌>` 或查询参数 `access_token` 取，和桥手里最新的那个（握手交来的，推送换过的照换过的，第 1 条）按常数时间比；对不上、桥手里没有令牌的 401（O-20：去掉了 O-16 补二「对不上时重读一次配置再比」，推送来了就换，用不着读盘）。令牌换了、删了以后，这个端口照旧令牌连着的那一条断开（AUD-2，2026-11-18 项目主人定：审计 #104，泄露的旧令牌连进来的不该一直连着；以前不断），NapCat 照新的重连；令牌删了的，以后连进来的一律 401。不是 WebSocket 的升级请求 400；算出来的 `Sec-WebSocket-Accept` 放不进回应的头（照说不会），也是 400，不升级。机器人的号照 `X-Self-ID` 头取，没有的等第一条事件的 `self_id`。同一个号再连进来，新的顶掉旧的；I-96（审查 I2-4，项目主人 10-30 定）起只认同一个端口上的顶替：这个号已经从别的端口连着的，新的登记不上、关掉，记一行 `WARN napcat connection refused, bot on another port`（令牌只管到端口）；号认下以后，事件里报的 `self_id` 对不上的丢掉、记一行 `WARN frame for another bot dropped`。号认出来了（连上时的 `X-Self-ID`，或者第一条事件），告诉跟核心的那一头（`Event::Connected {bot}`，O-25 中）：排着的照先后发出去（「出站队列」第 3 条）。
3. **对端是谁**：连上以后调一次 `get_version_info`，把实现的名字和版本记进运行日志（18 第十三节：排查时先确认连着的是哪个实现）。quirk 表随后面的步子。
4. **调用**：发出去的动作带 `echo`（桥自己编，同一条连接里不重），等带同样 `echo` 的回应，等了 `call_timeout_seconds`（出厂 10 秒）还等不到算失败；发图、传文件、合并转发等 `send_media_seconds`（出厂 30 秒，I-129）；连接断了，在等的都算失败。
5. **收消息**：`post_type = message` 的私聊（`message_type = private`）、群消息（`group`，O-22，「群消息」）和 `post_type = notice` 的两种撤回（O-22，「撤回」）、她被禁言和解禁（`group_ban`，O-25 中，「出站队列」第 7 条）、`post_type = request` 的加好友和群邀请（O-27，「好友请求」）才看；机器人自己发的（`user_id` 等于 `self_id`）不看；别的事件（别的通知、入群申请这类别的请求、心跳、生命周期）记一行调试日志就丢。
6. **读出文字**：`message` 是段的数组时，取 `text` 段的 `data.text` 依次接起来；是字符串（CQ 码）时，去掉 `[CQ:…]`，再把 `&#91;`、`&#93;`、`&#44;`、`&amp;` 换回来。图片、表情这些别的段不进正文（记进场所的格的 `media`，第 8 条）。接出来的字去掉首尾空白是空的、又没带东西的，不送。
6a. **下载的回执**（I-247，2026-11-17 项目主人验收第 35 条：主人下载了她发的文件，她接着回了一轮）：对方下载了她传的文件，QQ 那边出一条灰色的「你已成功下载文件」，NapCat 推来的却是一条普通私聊消息，发的人是对方，只有那个文件段。她传成了的文件（`qq_send_file`、`show` 传成文件的，「展示」）按场所记下名字和字节数，只在内存里：每个场所最近 16 份，24 小时作废，桥重启就没了。私聊来一条没有字、没有 @、没有引用和转发、只带一个文件的，名字、字节数都对得上这个场所记着的一份：记进聊天记录，不找会话、不开一轮，记一行 `INFO download receipt, not taken venue=… message=… name=…`。对不上的照常办（对方真发来的文件，记录里 9 月起 9 条都是）。
7. **找会话**：`venue.session {venue: "qq:private:<user_id>", kind: "private", peer: "qq:<user_id>", titles: false}`。场所编号由群聊内核的 `Venue::new("qq", VenueKind::Private, <user_id>)` 拼，平台上的人由 `miyu_chat::person("qq", <user_id>)` 拼，桥不手拼（`chat.md` 第七条第 1 条）；平台照这件事是哪个平台的拼（I-70 上：驱动交来的事带着平台，`qq` 是 OneBot 驱动的），会话记着开它时场所的平台，回执、回话、撤回照它找号，不照跟核心的那一头手里的某一个；拼不出来的（号是整数，照说不会）记一行运行日志 `WARN`、这条不送，不 panic。桥在内存里记着「场所 → 会话编号」，每个场所只在桥起来以后第一次来消息时问；回 `session_not_found` 这类会话不在了的，忘掉、再问一次。对方不在白名单里的，问以前先经 `venue.binding {id: "qq:<user_id>"}` 问是不是终端管理员（结果按号记一阵，同「陌生人的私聊」；施工 I-65：核心 SU-1 起握手不回桥自己的账号，原来「回应的属主等于桥自己」认不出了），回 `{"owner": false}` 的不是终端管理员（I-71，核心 SU-4 中起回布尔，原来回账号），不问 `venue.session`（免得核心造一个空会话）；问不到的（不是核心拉起的桥，核心回 `needs_approval`）照常问 `venue.session`，由核心定。不是终端管理员的：对方（`qq:<user_id>`）在白名单 `im.whitelist` 里的照常接（O-27，2026-10-10 项目主人定：会话关在沙盒里，每一条照第 8 条开回合，不过进站链：睡觉、限流本来都不管白名单成员）；不在的是陌生人：「其他私聊」卡让接、进站链放行或只记下的照白名单成员的办法接（O-60，「陌生人的私聊」），别的不接，这个人的消息不进任何会话、不回话，同一个人只记一行运行日志 `INFO not admin or whitelisted, not taken`，会话编号不记进「场所 → 会话」、不订阅，下一条照样再问（「施工时定的」第 49 条）。白名单成员、照卡片接的陌生人的 `venue.session` 照这个私聊套出来的场所规则带 `persona`、`preset`、`cwd`（同「群消息」第 3 条，「施工时定的」第 146 条；陌生人的 O-60）；终端管理员、不接的陌生人的不带（第 68 条）。不是白名单成员的私聊（终端管理员本人；桥问以前认不出，陌生人的会话本来就不接）多带 `profile: true`（O-39：核心照会话的属主挑，属主是管理员本人的才在 system 里带上「关于你」，别的写了也不带，`venues.md`「`venue.session`」）；白名单成员的、群的不写这一格（不写，不是写假，「施工时定的」第 241 条）。白名单换了（推来 `extension.config`），私聊找过的会话都从「场所 → 会话」里忘掉，下一条照新的白名单再问：删了的人不再接，终端管理员的找回来还是那一个，再订阅一次不重（「施工时定的」第 147 条）。
**斜杠命令**（O-19，2026-10-08；`venues.md`「斜杠命令」、`protocol.md` 的 `command.run`）：第 7 条找到会话以后、第 8 条以前走这一段（不占编号）。

`/model`（I-53，2026-10-27 项目主人：QQ 里打 `/model` 没反应。核心没有这条命令，终端里那个是终端自己做的；I-57 同日又定搜和换分开；I-191 11-10 定全列、带编号）：桥自己办，不交核心，只给终端管理员和场所规则 `managers` 里的人（同听得到被拒的那一句的），别人打的照原来交核心。`/model` 说这个会话现在用哪个模型（卡片上选了的，没选的「跟随默认（…）」），再说一行怎么用；`/model search` 照核心 `model.list` 的池和模型全列、每行 `<编号>. <名字>`（池在前，从 1 起），`/model search <关键词>` 只列对得上的（模糊找同后台选模型，I-50，比的时候只看小写的字母数字），编号照全部里的那个，正在用的标「（正在用）」；`/model <编号>` 照编号换，`/model <名字>` 只认确切的名字（不分大小写；只写最后一个 `/` 后面的模型那一段、又只有一个对得上的也算），写进这个会话的卡片 `model`（项目主人定：改卡片，同后台卡片上选，`cards.save_one`），对不上的说没有、提示看编号；`/model 默认`（`default`）去掉卡片上的模型。这个会话还没有自己的卡片的先建一张、只写模型（I-191），不改兜底卡。回的那一句照回执发、不撤回，画成图的照原样显示标点（`long::literal`），字在 `cards/human/page.json` 的 `model-*`（`command/model.rs`）。 `/persona`、`/preset`（I-194，11-10）同 `/model`：能选的照 `persona.list`、`preset.list`，列成「名字 (编号)」，编号、名字都认；三条命令的卡片都照这个连接的号找（这个号的那张，没有的改整个平台的，都没有的建一张这个号的）；怎么用一行一条。

群里的 `/loop`（I-239，2026-11-14 项目主人定）：群里只当自主循环（卡片 `glance`）的开关，桥自己办、不交核心；私聊的照旧交核心（核心的循环）。光打 `/loop` 打开这个群卡片上的 `glance`，`/loop off` 关上，带间隔、带话的回一句用法「群里只有 /loop 和 /loop off」。谁能用同 `/model`（终端管理员、`managers`），别人打的什么都不回、也不交核心。改卡片同 `/model`（这个号的那张，没有的改整个平台的，都没有的建一张这个号的）；回执不撤回，字在 `cards/human/page.json` 的 `loop-*`（`command/looping.rs`）。

1. **认**：私聊的文字去掉开头的空白（照核心的认法，Unicode 的空白）以后以 `/` 开头的，先当命令交 `command.run {session, text, as: {external}}`：`text` 照原样（同第 8 条，不去掉空白），`as.external` 同第 8 条；`cwd` 不带（场所会话没有头所在的目录，相对路径照会话现在的工作区接）。请求的 `id` 和第 8 条同一个拼法（`qq:<机器人的号>:<消息编号>:<时刻>`）：一条消息要么是命令、要么是话，编号只用一次；断线重发、平台重发核心都只执行一次（`command.run` 第 7 条）。会话不在了照第 7 条忘掉、再找、再交一次。
2. **成了**：回应的 `said` 原样经 `send_private_msg` 发回给这个人，和她的回话走同一条路（第 10 条：入队，收进它的那个机器人号现在的连接，空的不发、没连着的排着，「出站队列」）。她不开新的一轮。同一条消息重发的，核心回的和头一次一样，回执照样再发一次，命令只执行一次。
3. **不是命令**：核心回 `unknown_command`（认不出的 `/xxx`；`/` 后面是空白、只有一个 `/` 的也是，`command.run` 第 1 条）：照普通的话走第 8 条，同一个编号，她照常看到（例如有人发一个路径 `/home/...`）。
4. **被拒**：别的原因（`command_not_allowed`、`owner_only`、`turn_running`、`nothing_to_clear`、`memory_unavailable`、`memory_too_long`、`path_unreadable`、`bad_params`……）：核心拒绝的回应里 `error.message` 就是照这个连接的语言写好的那一句（`protocol.md`「出错」「给人看的字」），原样发回给这个人（同第 2 条那条路）；不交给她，核心什么都不记。O-47 起（2026-10-17 项目主人定：QQ 里只有管理员跑命令时才出现系统口吻的话）只发给终端管理员和场所规则 `managers` 里的人（`as.role` 是 `manager`；终端管理员：私聊接进来、对方不在白名单里的，别的问 `venue.binding`，群里问不到的照他在这个群说过的话带不带 `owner`），别人被拒什么都不发，只记运行日志。场所会话没有记忆（`memory.md`），私聊里 `/remember` 回的是 `memory_unavailable` 那一句。
5. **运行日志**：成了记 `INFO command ran venue=… message=… command=<正名>`（正名照回应的 `command`），被拒记 `INFO command refused venue=… message=… reason=<原因码>`，不是命令记 `DEBUG not a command venue=… message=… reason=…`、再照第 8 条记；回执、被拒的那一句发出去和她的回话一样记 `reply sent`。都不记原文（`/remember` 后面是人说的话）。
6. **`/stop` 打断这一轮**：桥不等她的回话（第 8 条、这一段都只等核心的回应），不会卡住；她这一轮没说出字的，照第 10 条不发空的。
   - **别的命令碰上她还在说**（I-55，2026-10-27 项目主人：群里一直有人说话，她总在一轮里，`/clear` 一直被拒）：核心回 `turn_running` 的（`/clear`、`/compact`、`/undo` 这些；核心判过谁能用以后才拒这个，桥不另查是谁打的），先 `session.interrupt {session, queued: "keep"}` 打断这个会话的那一轮（排着的留着），记 `INFO turn interrupted for a command`，再用这条消息的命令编号加 `:forced` 跑一次（同一个编号核心只算一次），照这一次的回应走第 2、4 条。打断不了的（`not_running` 除外）记 `INFO turn not interrupted for a command … reason=…`，照原来被拒的走第 4 条。被打断的那半截照「她的话」不发（I-52）。守着它的：`tests/commands.rs` 的 `clear_cuts_in_on_a_turn_still_running`。
7. **群里的回执撤回**（O-25 上，18 第十节「命令回执带着 3 秒后撤回入队」）：群里发回去的那一句（第 2 条的回执、第 4 条被拒的那一句，「群消息」第 7 条；和别的一样入队、排着，O-25 中）NapCat 回了编号的，等 `bridge.json` 的 `receipt_recall_seconds`（出厂 3 秒），经收进这个群的那个机器人号那时的连接调 `delete_msg {message_id}` 撤回。撤成了记 `INFO receipt recalled venue=… message=<回执的编号>`；没连着、失败、发的时候 NapCat 回的里没有编号的记 `WARN receipt not recalled venue=… …`。发命令的那条消息不撤；私聊的回执不撤。O-47 起成了的回执撤不撤照配置项 `im.recall_receipts`（命令的正名，回应的 `command`；出厂 `clear`、`clear-memory`），被拒的那一句照旧撤。不过出站链：回执是核心写的，不是她的话（「施工时定的」第 114 条）。

8. **发进去**：不是命令的（上面「斜杠命令」第 3 条）`session.send {session, text, as: {external: "qq:<user_id>"}}`（`as.external` 和第 7 条的 `peer` 是同一个，照第 7 条拼），请求的 `id`（命令编号）是 `qq:<机器人的号>:<message_id>:<time>`（`chat.md` 第七条第 1 条；头一段照这件事、这个会话是哪个平台的，I-70 上）：断线重连、平台重发，核心都只收一次（`venues.md`）。`time` 是事件里平台给的时刻，整数秒，写成整数的字符串也认（和号一样）；加上它，NapCat 重置本地库以后消息编号重号，新消息也不会被当成重发吞掉。没带 `time`、读不出来的照 `0` 拼，消息照送（「施工时定的」第 20 条）。回的是重了，当成功。O-22 起带上场所的格 `venue`（`venues.md`「场所的格」）：`msg`、`name`、`reply_to`、`media`、`show_ids` 照「群消息」第 2、6 条认、洗，`show_ids` 照这个私聊套出来的场所规则；`my_name`（I-38）是收进这条私聊的机器人号的 QQ 昵称（`get_login_info`，记 `member_names_seconds`；问不到的同样期限以内不再问、不写）；不写 `ambient`、`asleep`（私聊每一条都开回合，第 7 条不接的陌生人照旧不接）。正文照旧只取 `text` 段（第 6 条）；去掉首尾空白是空的、又没带东西（`media` 是空的）的不送，带了东西的照送（O-35，「施工时定的」第 215 条：核心照 `media` 写出 `[msg=…]` 和记号，她看得到、能取）。当原图交进来的那几样（「平台工具（二）」第 3 条）在 `media` 里记 `shown: true`（O-35，`venues.md`「场所的格」）：核心写记号时跳过它们，免得她看到两遍。合并转发（O-34）：正文后面每个转发空一格接一个占位 `[forward]`（同群消息正文里的写法；QQ 的合并转发是单独的一条），`forwards` 照「群消息」第 6 条展开，只有转发的私聊也送。`command.run` 不带 `venue`（它不收这一格）。
9. **订阅**：找回一个私聊的会话以后订阅它的事件流（群的从头订阅，O-23，「群里怎么叫她」第 1 条），不写 `after`：只要订阅以后的新事件，桥重启不会把以前的回复再发一遍。O-32 起桥起来时（每次连上核心、握手以后）列出来的私聊（`venues.md`「列场所会话」：主人名下、QQ 平台的场所会话，每个场所最新的一个）照第 7 条认：白名单成员的、终端管理员的（问核心的 `venue.binding`，问到的同「平台工具（一）」第 3 条记 `binding_seconds`；核心拒了的记一行 `WARN binding not asked id=…`、不接）接，陌生人的、从白名单里删了的不接；接的从头订阅一次（`after: 0`）：补来的不照常发，认出发到哪，期限以内、没入队的补发（「出站队列」第 6 条），这一轮入队了的照日志补回 `Spoken`（第 10 条：重启以后同一轮里照旧去重）；补完以前推来的新的她的话也照补发那条路发（同「群里怎么叫她」第 1 条，O-32 补）；「场所 → 会话」不记，下一条照第 7 条再找（找回同一个，再订阅一次不重）。
10. **发回去**：事件流里每来一条 `message.assistant`，取它的 `text` 块依次接起来（思考、工具调用不发）；这一轮她调过 `skip_reply` 的不发（O-26，「提供者和不说话」第 3 条），先过出站链（O-25 上，同「群里怎么叫她」第 9 条：`target` 两样都是假；`sent` 是桥这一轮自己入队了的那几段，入队记成了就算上，内存里一个会话一份，换回合就清，桥重启就丢，「施工时定的」第 113 条），丢了的记一行、不发；过了的照 `plain` 转成纯文本、`split` 照这个私聊套出来的 `Params::split_chars` 拆开，一段一条入队（「出站队列」，O-25 中），照先后 `send_private_msg {user_id, message: [{type: "text", data: {text}}]}` 发回那个私聊（拆出来是空的不发）。哪条连接：这个会话是哪个机器人号收进来的，就用那个号现在的连接；没连着的排着，连上了发（「出站队列」第 3 条）。私聊不记 `venue.delivered`。
11. **断开**：NapCat 断了，等它自己重连，桥不退。标准输入读到头（核心请它退出，或者核心不在了）、标准输出写不进：桥停下，退出码 0，不说话，运行日志记一行 `INFO core closed, stopping`；读到头 5 秒内退出（核心等 5 秒，没退的杀掉）。崩了以后由核心退避重启（O-18，「施工时定的」第 5、21 条）。跟核心的那一头崩了、发回话的任务崩了（都是 bug），说一句带原话、退出码 1，运行日志记一行 `ERROR`。Ctrl+C、SIGTERM 也是好好停下，退出码 0。
12. **运行日志**：照 `miyu-log` 写日志目录（`MIYU_LOG_DIR`，没给的照 `DataRoot::package_logs`，I-121）里的 `miyu-im.log`，满了照核心的换法。消息正文不进运行日志，只记场所、消息编号、字数（`28-运行日志.md`）。

**群消息**（O-22，2026-10-09；施工单「要定的」三条照推荐定：QQ 的群主、管理员不算 `manager`，@ 的名字照群成员的缓存、拿不到写号，合并转发、卡片写占位）：群里的每一条消息都记进这个群的场所会话，一律旁听，交 `session.send` 时不开回合（18 第五节）；记下以后判要不要开回合是「群里怎么叫她」（O-23），出站链（O-25 上）、出站队列（O-25 中）见「群里怎么叫她」第 9 条、「出站队列」。不占编号，和「斜杠命令」一样（「施工时定的」第 57 条）。

1. **认**：`post_type = message`、`message_type = group`，带得出 `self_id`、`user_id`、`group_id`、`message_id`（整数，写成整数的字符串也认，同第 5 条）；`time` 同第 8 条。机器人自己发的不看（第 5 条，「施工时定的」第 69 条）。
2. **认段**（`im/segments.rs`）：`message` 是段的数组时一段一段认：

   | 段 | 记成 |
   |---|---|
   | `text` | 正文，`data.text` 照原样接 |
   | `at` | `data.qq` 是 `all` 的：`mentions_all`，正文里不写（「施工时定的」第 60 条）；是号的：正文里写 `@名字`（第 5 条），是机器人的号的记 `mentions_me`，别人的进 `mentions`（照先后、不重） |
   | `reply` | `reply_to`：`data.id`；几段的只认第一段 |
   | `image` | `image`；`sub_type` 是 1 的（表情包）记成 `sticker`；带 `emoji_id` 的（NapCat 把商城表情发成 `image`）记成 `sticker`，`name` 取 `summary`。都照图取（`get_image`，O-33） |
   | `mface` | `sticker`，`name` 取 `summary` |
   | `face`（QQ 的小黄脸） | `sticker`，`name` 取 `raw.faceText`（有的话） |
   | `record` | `voice` |
   | `video` | `video` |
   | `file` | `file`，`name` 取 `name`、`file_name`、`file` 里头一个有的 |
   | `forward`（合并转发） | 正文里写占位 `[forward]`；O-34 起交以前展开，写进场所的格的 `forwards`（第 6 条） |
   | `json`、`xml`（卡片） | 正文里写占位：读得出的写成 `[card: 来源 \| 标题 \| 简介 \| 链接]`（施工 I-316，12-07 项目主人报她看不到分享卡片的内容；图文分享照 `meta.news` 这类的 `tag`、`title`、`desc`、`jumpUrl`，小程序照 `meta.detail_1` 的 `title`（来源）、`desc`（标题）、`qqdocurl`，别的照 `prompt`，`xml` 照 `brief`；别人写的字洗过、限长短），一样都读不出的照旧 `[card]`。只有卡片的消息照旧算没有字 |
   | 别的（`poke`、`dice`、`rps`、`markdown`……） | 不记 |

   带的东西的平台编号取 `data` 里 `file_id`、`file`、`id`、`emoji_id` 头一个有的（字，或者写成十进制的整数），一个都没有的那一样不记。大小（O-33）取 `file_size`：非负整数，NapCat 照 NT 给的是字，整数也认，读不出的不写；NapCat 的段里没有时长（`video`、`record` 只有 `file_size`，照主线源码 `api/msg.ts` 核过），不记。怎么取（O-33）：`image` 段照图取（`get_image`），`video`、`file` 照文件取（`get_file`），`record`、`face`、`mface` 取不了。记下时不下载：冲她来的那条的图、她要看的才取（「平台工具（二）」）。`message` 是字符串（CQ 码）的照第 6 条只读字，@、引用、带的东西都不认（「施工时定的」第 62 条）。
3. **找会话**：先把场所规则套到这个群上（`Loaded::at`；隔 `rules_check_millis` 才看一眼系统的变没变，「场所规则和出厂数据」第 3、5 条）。`venue.session {venue: "qq:<机器人号>:group:<群号>", kind: "group", titles: false, persona?, preset?, cwd?}`：`persona`、`preset` 照规则的同名项，`cwd` 照 `workspace`，没设的不写。`titles: false`（I-24，核心 O-43）：场所会话不自动起标题，群、私聊都是（私聊同第 7 条）；群名、对方就是它的名字，自动起的只是头一句话的概括，还多花一次请求。场所编号经群聊内核拼（`Venue::with_bot("qq", <收到它的机器人号>, VenueKind::Group, <群号>)`，桥里是 `Platform::venue`；I-81 起带机器人号，同一个平台几个号各是各的场所），拼不出的同第 7 条。群的会话核心关在沙盒里（I-71，核心 SU-4 中）：群里不照第 7 条认陌生人。回 `unknown_persona`、`unknown_preset`、`preset_invalid`：这一条不记，同一个群只记一行运行日志 `WARN group not recorded, fix the venue rules venue=… reason=…`（桥起来以后，同私聊的陌生人，「施工时定的」第 66 条）；别的原因同第 7 条。会话编号记进「场所 → 会话」（第 7 条），会话不在了同第 7 条忘掉、再找一次。找到了从头订阅（O-23，「群里怎么叫她」第 1 条；O-22 不订阅，「施工时定的」第 64 条）。
4. **发的人**：`as: {external: "qq:<user_id>", role}`：`role` 照规则的 `managers` 认，这个人的平台身份在里面的是 `manager`，别的 `member`；QQ 的群主、管理员不自动算（`managers` 管的是谁能用管理命令，和群管理员是两回事，「施工时定的」第 58 条）。终端管理员由核心照对应表认（记成外部身份带 `"owner": true`，核心 SU-6 上以前是带 `owner`），桥不另报。
5. **正文**：照段的先后接起来。`@名字` 的名字照群成员的缓存（`im/members.rs`）：按群、按号记 `bridge.json` 的 `member_names_seconds`（出厂 600 秒），过了的不用。每一条群消息的发的人顺手记下（名字同第 6 条的 `name`，没有的不记）；@ 了缓存里没有的人，经收进这条消息的那个机器人号现在的连接调 `get_group_member_info {group_id, user_id, no_cache: false}`，回的 `card` 去掉首尾空白不空的照它、不然 `nickname`，记下。没连着、过了时、失败、回的两个都是空的：写 `@<号>`；这一条里有一个调不成的，后面缓存里没有的不再调，也写号（「施工时定的」第 59 条）。名字照第 6 条洗过。O-31 起缓存另记身份（`sender.role`、`get_group_member_info` 回的 `role`），见「平台工具（一）」第 7 条。
6. **记**：`session.send {session, text, as, venue}`，命令编号同第 8 条（`qq:<机器人的号>:<消息编号>:<时刻>`）。`venue` 的格（`venues.md`「场所的格」；假的、空的格不写）：
   - `msg`：消息编号写成十进制的字。
   - `name`：`sender.card` 去掉首尾空白不空的照它，不然 `sender.nickname`；去掉控制字符，截到 64 个字符；去掉首尾空白是空的不写。
   - `my_name`（I-38，核心 E-1修三，2026-10-26 项目主人定）：她在这个群叫什么，核心拿它认出群里说的「Miyu」是她自己（不然会把她记成一个认识的人）。照群成员的缓存取收进这条消息的那个机器人号（第 5 条，同问别人的名字：群名片空着的就是昵称）；缓存里没有的问一次 `get_group_member_info`，问不到的这个群 `member_names_seconds` 以内不再问、不写。`group_card` 通知来了缓存跟着改（清掉的忘掉，下回问到的是昵称），下一条就带新名字。洗法同 `name`。补拉回来的（O-40）带此刻的。
   - `place`（I-54，核心 E-4，2026-10-27 项目主人定「她看得到每条记忆在哪儿发生的」）：这个群此刻叫什么，只给记忆（核心记下记忆时存成它的 `place`，渲染她上下文的地方都不读，请求一个字节都不因它变）。照「群名」第 1 条问到的（按群记，问不到的照上一次问到的，从没问到的不写）；洗法同 `name`。私聊不写。
   - `reply_to`：引用的编号，1 到 128 个字符、没有控制字符的才写。
   - `mentions`（平台身份 `qq:<号>`）、`mentions_me`、`mentions_all`：第 2 条。
   - `media`：第 2 条；编号 1 到 128 个字符、没有控制字符的才记，不合的那一样不记、消息照记；`name` 同 `name` 的洗法，截到 200 个字符（「施工时定的」第 63 条）；有大小的写 `size`（O-33）。
   - `ambient`：一律真。
   - `asleep`：此刻落在这个群的 `sleep` 规则里的真。照群聊内核的回合闸问（`gate()`，只交睡眠：闸说推迟就是睡着），时区照本机此刻的偏移（「施工时定的」第 65 条）。
   - `show_ids`：规则的 `show_ids` 是真的才写。
   - `forwards`（O-34，2026-10-11；施工单「要定的」三条照推荐定：一个转发放 20 条、套两层、转发里的图和文件只写记号）：正文里的每个合并转发照先后展开（`route/forwards.rs`）。段里内联了消息的（NapCat 开了解析合并转发，套在里面的也内联）照它；没有的经收进这条消息的那个机器人号现在的连接调 `get_forward_msg {id}`（等一次 `call_timeout_seconds`），回应的 `data.messages` 是里面的消息。每条照同一套认段：字照原样接，@ 写成 `@名字`（群里照群成员的缓存，不另问；没有的、私聊的写号），带的东西同 `media` 的洗法；I-75 起带上 `index`（O-34 原来只写记号、取不了）：接着这条消息自己带的几样编号，照展开的先后、每条先数带的再数套着的转发，名字没有、超了限额没放进去的那几条照样数；打不开的转发（取不到的，照限额没去取又没内联的）它和后面的都不编（`miyu-im/src/media/numbered.rs`）。核心写成 `[image #<编号>: …]`，她照这条的 `msg` 和编号 `fetch_media`（「平台工具（二）」第 4 条）；`name` 照节点的发的人（`sender` 的群名片、昵称，同 `name` 的洗法），都没有的写号，号也没有的这一条不放、算进 `more`；`text` 只夹到核心的 4096 字节（截在字的边界上，核心审时建议；I-253 起不再先截到 `forward_chars` 个字符）；里面又是 `forward` 的照层数往下取。限额照 `bridge.json`：一条消息最多展开 `message_forwards` 个，多的只留占位；套 `forward_depth` 层，再深的只留占位、不调；一个转发几条都放（I-253 起不再限 `forward_nodes` 条），放不下核心整条上限的记进 `more`。核心不再限条数、长短（核心 O-34 补，I-255），只剩连接上一行 1 MiB：照写进 JSON 的字节数一条条放，合起来到 960 KiB 为止（留 64 KiB 给这条消息别的格），放不下的算进 `more`；一条都放不进的转发不交。取不到的（没有编号、没连着、NapCat 回失败、等不到、回的不是消息的数组）只留占位，记一行 `WARN forward not expanded venue=… message=… why=…`（`why` 是 `no-id`、`unreachable`、`failed`、`unanswered`、`unreadable`、`skipped`），这一条后面要调的不再调（`skipped`，同第 5 条 @ 的名字）。找到了会话才展开（同冲她来的那条的图），陌生人的私聊不调。
   - `quoted`（I-238，2026-11-14；核心 QT-1；私聊的 I-245，2026-11-16 项目主人定，核心 QT-2）：群消息、私聊引用了一条的（`reply_to` 写了的），展开转发以后经收进这条消息的那个机器人号现在的连接调 `get_msg` 取回那一条（等一次 `call_timeout_seconds`；Telegram 照收的时候 `reply_to_message` 带着的那一整条答，不另问），写法同 `forwards` 里的一条 `{name, text, media?, forwards?}`：`name` 照 `sender` 的群名片、昵称（同 `name` 的洗法），都没有的写号；正文、@ 的名字、`text` 的截法同转发里的一条；里面的转发从第一层数、照 `forward_depth` 展开；带的东西照那一条自己的编号数（I-245，2026-11-16 项目主人定）：从 1 数、再数里面的转发，同 `fetch_media` 照那一条的 `msg` 数的，她没被叫到时也能照 `reply-to` 的编号自己取来看；她取不到的（私聊里她自己说的，`fetch_media` 当没有）不编。冲她来的这一条，引用的那一条的图另取原图带上（「平台工具（二）」第 3 条），不是这个聊天的不取（`picture not fetched … why=elsewhere`）。和这条消息的转发合起来算核心的整条上限，转发先放。那一条在不在她的日志里桥都取，写不写由核心定（2026-11-14 主会话定；QT-2 起带了的一律写在 `reply-to` 下面，2026-11-16 项目主人定）。取不到的（没连着、NapCat 回失败、等不到）、取回来的不是这个聊天的（群里的：私聊的、别的群的；私聊的：群里的、别的私聊的，对方和机器人号自己说的才算这个私聊的。别处的话不往这里带）、没名字没号的、放不下的不写，记一行 `WARN quote not fetched venue=… message=… quoted=… why=…`（`why` 是 `unreachable`、`failed`、`unanswered`、`unsupported`、`elsewhere`、`nameless`、`full`）；这一条的转发取不到的照样问一次（过期的转发和引用的那一条不相干）。

   冲她来的（第 4 条的「冲她来」：@ 她、引用她、关键词开头）交以前取这一条和它引用的那一条的图，`attachments` 带上（O-33，「平台工具（二）」第 3 条）。

   正文去掉首尾空白是空的、又没有带的东西的，不送（记一行调试日志 `nothing to send`）。只有带的东西的照样交，`text` 是空的字：核心 O-13 补以后收它，记成没有内容块的 `message.user`（`venue.media` 照记）；桥没有为它改（「施工时定的」第 67 条）。成了记一行 `INFO message sent in venue=… message=… chars=…`，和私聊一样，不记原文。
7. **斜杠命令**：正文去掉开头的空白以后以 `/` 开头的，照「斜杠命令」交 `command.run {session, text, as}`（`as` 带 `role`，不带 `venue`）；回执、被拒的那一句经 `send_group_msg {group_id, message}` 发回这个群，走收进它的那个机器人号现在的连接（同第 10 条：入队，空的不发，没连着、她被禁言的排着），发出去 3 秒后撤回（O-25 上，「斜杠命令」第 7 条）；认不出的照第 6 条记成旁听。

**戳一戳**（I-248，2026-11-17 项目主人定：私聊里戳她开一轮；群里戳她照群里的规则判回不回（施工 I-278 下，12-02 项目主人定：是次要触发，同概率触发）；戳别人的只记进聊天记录。QQ 原来叫「拍一拍」，给人看的字一律写「戳一戳」；核心 VP-1）：`post_type = notice`、`notice_type = notify`、`sub_type = poke`，`user_id` 是戳的人，`target_id` 是被戳的人，群里的带 `group_id`（驱动 `onebot/poke.rs`）。
1. **戳她的**（`target_id` 是收到它的机器人号）：驱动交成戳的人发来的一条（`Posted::poke`）：没有字和段，编号是驱动收到那一刻的毫秒数（平台不给编号；比 QQ 的消息编号大，撞不上，`chat::is_poke` 照它认），群里的名字照群成员的缓存补。之后照私聊（「怎么走」第 6 到 10 条）、群消息（「群消息」）的路走：私聊照认人、睡觉、限流开一轮；群里是次要触发 `Poked`（`chat.md` 第三条第 5 条下；施工 I-278 下以前当作冲她来的、同 @ 她）：开着主动回复判断的谁戳都交判官，判不了的只记下；关着的直接开一轮；开关、睡觉、限流、支线照旧。场所的格写 `poke: true`，不写 @ 了她；核心照它画成平台事实（`{name} poked you (a QQ nudge: they double-clicked your avatar)`，VP-1）。聊天记录里记成一件 `poked`（对谁是她，谁做的是戳的人），不记成一条话。回她的那一句不自动引用、不贴表情：平台上没有那一条。
2. **后缀**：戳的人在 QQ 里自己设的后缀（「戳了戳你的小脑袋」里的「的小脑袋」）：NapCat 的 `raw_info` 是那条灰条拆成的几段，`type` 是 `nor` 的是字，第一段是动作（「戳了戳」「拍了拍」），后面的接起来是后缀；洗法同名字（截 64 个字符），写进场所的格的 `poke_text`，核心照不可信的字转义接在那一行后面。NapCat 的源码已不公开、文档没写，这是照记得的样子认的：戳她的那一次把整份 `raw_info` 记一行 `INFO poke raw user=… raw=…`，照真机核对。
3. **戳别人的**：群里的记一件 `poked`（对谁是被戳的人，谁做的是戳的人），只进聊天记录，不交核心；私聊里的（戳自己）、她自己戳的不认。消息记录页写「{谁} 戳了戳 {谁}」。

**撤回**（O-22）：`post_type = notice`、`notice_type = group_recall`（群，带 `group_id`、`user_id`、`operator_id`、`message_id`）、`friend_recall`（私聊，带 `user_id`、`message_id`）。记 `events.append {session, kind: "venue.recalled", body: {msg: "<message_id>", by: "qq:<撤的人>"}}`：撤的人群里是 `operator_id`，私聊是 `user_id`。会话照「群消息」第 3 条（群）、第 7 条（私聊：陌生人的照旧不接，白名单成员的照接，O-27）找；会话不在了同第 7 条再找一次。命令编号自己编（同 `venue.session`）：平台不重发通知（「施工时定的」第 70 条）。成了记 `INFO recall noted venue=… message=…`，被拒的 `WARN recall refused venue=… message=… reason=…`。

**好友请求**（O-27，2026-10-10 项目主人定；18 第十一节「好友请求」）：不占编号，同「撤回」。

1. **认**：`post_type = request`、`request_type = friend`，带得出 `self_id`、`user_id`（整数，写成整数的字也认，同第 5 条）、不空的字 `flag` 的是加好友；`request_type = group`、`sub_type = invite`，带得出 `self_id`、`user_id`、`group_id` 的是邀请她进群。入群申请（`sub_type = add`，随入群审批那一步）、没带 `flag` 的、别的请求照第 5 条记一行调试日志就丢。
2. **加好友**：发的人（`qq:<user_id>`，经群聊内核拼）在白名单 `im.whitelist` 里的，另起一个任务经收到请求的那个机器人号现在的连接调 `set_friend_add_request {flag, approve: true}`（`flag` 照原样交回）：成了记 `INFO friend request approved bot=… user=…`，没连着、NapCat 回失败、等不到的记 `WARN friend request not approved …`。不在白名单里的不回、放着（不拒：人在 QQ 里还能自己处理），记一行 `INFO friend request left pending bot=… user=…`。终端管理员桥认不出（对应表在核心，「施工时定的」第 145 条）：要她自动通过的，把号也写进白名单。
3. **群邀请**：不回、放着，记一行 `INFO group invite left pending bot=… group=… user=…`。
4. 验证消息（`comment`）、`flag` 不进运行日志。不交给核心、不进任何会话。

**群里怎么叫她**（O-23 上，2026-10-09；施工单「要定的」四条照推荐定：终端管理员照核心记下的 `by` 认、只有主线、当没被禁言、要问判官的两条路只记判断）：群消息记下以后（「群消息」第 6 条），照群聊内核判这一条怎么办，该开回合的经 `session.respond` 开（`venues.md`「照记下的几条开一轮」），她的回话发回群里。这一步只走不用判官的路：没条件的只记下，终端管理员冲她来的直接回（Q4：当时只有终端管理员的 @ 不过判官；O-27 起白名单成员冲她来的也直接回，第 10 条）；要问判官的两条路只记一笔判断、不回（判官随 O-23 下）。不占编号（「施工时定的」第 57 条）。

O-23 下（2026-10-09；施工单「要定的」三条照推荐定：放下在判的请求不真的取消、回来的回答丢掉，判官的全局并发和排队等多久放 `bridge.json`，违规时给她看的那句预检结论这一步不做）接上判官：线路规程四种分开走（第 10 条），同一个人在顶替窗口里补发的照群聊内核顶替（第 11 条），要问判官的经核心的 `model.call` 问（第 12 条）、读回答、算分（第 13 条），额度满了不问判官（第 14 条）；`ext.im.chat.decided` 记全（第 7 条）。核心的 `model.call` 在后台答（施工 8-20 补，`protocol.md` 的 `model.call` 第 2 条）：判官一次要几十秒，这段时间桥别的请求不等它，她的话、新的群消息照常走（「施工时定的」第 86 条）。

O-25 上（2026-10-09；施工单「要定的」三条照推荐定：一轮几条触发的引用最后一条，引用和 @ 只带在第一段，丢了的这一步只记运行日志）接上出站链：她的话先过群聊内核的出站链（清理、去重、引用和 @），过了的照纯文本拆段、第一段带上引用和 @（第 9 条；私聊同「怎么走」第 10 条）；群里的命令回执发出 3 秒后撤回（「斜杠命令」第 7 条）。

O-25 中（2026-10-09；施工单「要定的」六条照推荐定：排着的 60 秒过期、放 `bridge.json`，全员禁言不认，桥重启时入队了没结局的不补发，私聊不记 `venue.delivered`，去重入队记成了就算上，禁言的复查随 quirk 那一步）接上出站队列：她的话、提示、回执都先入队再发，失败、过期的记下；她被禁言时这个群的出站排着，进站链照投影算禁言（第 2、5、7、9 条，「出站队列」）。

O-36（2026-10-11；施工单 `O-36-群里的支线.md`「要拍板的」六条照推荐定：支线放在主线的投影里、抄进支线的话照推来的事件留着、`Queue` 照并进主线办、事实施工时在真实位置量、桥重启不找回支线、退信支线在记支线封存了记主线；核心那一半是 `session/fork.md`）接上支线：判下来要回的照群聊内核分派（第 6 条），主线忙、回的又不是这个人的，分叉一条支线去回（`session.fork`、`seal_after: 1`，第 7 条），两条线各回各的人；支线推来的事件照序号对照表换回主线序号收进主线的投影（第 2 条），她在支线说的话照主线的出站链、出站队列发，记在主线的日志里（第 9 条、「出站队列」）；开轮时交给别的线、还在回的消息各带一块事实（第 7 条）。支线跑完一轮核心就封存，桥照 `session.sealed` 从投影里去掉、退订（第 1 条）。

1. **订阅群会话**：桥起来时（O-32：每次连上核心、握手以后，NapCat 那头来的先排着）先经核心的 `venue.sessions`（`venues.md`「列场所会话」）列出名下的场所会话和终端管理员在 QQ 的私聊，群的订阅、记进「场所 → 会话」；私聊的照「怎么走」第 9 条。之后头一次来消息的群（新群，「群消息」第 3 条）照旧找了再订阅。订阅写 `after: 0`：核心先把日志从头补过来，再接着推新的（`protocol.md`「补发」）。补来的、推来的走同一条路收进这个群的投影（第 2 条）；回应的 `upto` 记下：序号不大于它的是从前的，她的话不照常发（桥重启不会把以前的回复再发一遍，同第 9 条）：补完了，期限以内、这一回合没入队的补发（「出站队列」第 6 条，O-32）。补完以前推来的新的（序号大于 `upto`：核心回应以前就可能推来，`protocol.md`「补发」第 1 条）她的话也照补发那条路发：这时起来时列出来的会话还不知道发到哪（O-32 补，「施工时定的」第 236 条）；这一轮不说话了的照第 9 条不发。发到哪：起来时还不知道这个会话是哪个机器人号收进来的，照日志里最近一条人说的话的命令编号（`qq:<机器人的号>:…`，「怎么走」第 8 条）认，场所照日志第一条 `session.created`；认不出的记一行 `INFO bot not known yet session=…`，等那个群来一条消息（这时她说的发不出去，同 O-32 以前）。核心拒了 `venue.sessions` 的（照说不会：桥是核心拉起的、清单写了平台的包；进程里的测试不是，回 `needs_approval`）记一行 `WARN venue sessions not listed reason=…`，照旧等每个场所来一条消息再找；订阅完了记一行 `INFO venue sessions followed count=…`。订阅不上的记一行 `WARN not subscribed`，这一条不记，下一条再找（同第 7 条）。掉了队（`resync`）照收到的最后一条的序号再订阅（`after` 写它），补来的照样收进投影、她的话不照常发，照「出站队列」第 6 条补发（O-32）。会话不在了（第 7 条）连投影一起忘掉，再找、再订阅。回应的 `persona`（这个群会话用的人格，照日志第一条 `session.created`，`protocol.md` 的 `subscribe`；没有这一格的是无人格）记下，判官照它带人格（第 12 条第 3 款，O-23 补）。支线（O-36）：分叉成了就订阅子会话，`after` 写分叉回来的 `upto`（补来的只有子会话自己的事件，`session/fork.md`「订阅」）；子会话推来的事件走支线那条路（第 2 条「支线」），不当成私聊；掉了队照收到的最后一条再订阅；收到 `session.sealed` 退订（`unsubscribe {session, stream: "events"}`）、忘掉，记一行 `INFO lane sealed session=… lane=…`。桥重启、再连上核心，支线不找回（施工单「要拍板的」第 5 条）：核心自己会在那一轮结束后封存它，代价是那一刻支线还没发出去的话发不出去，主线也看不到。
2. **从日志投影**（`chat.md` 第七条第 4 条那张表）：内存里只放从日志算得出的，桥重启照第 1 条重建。推来的事件照序号收，重的、更早的不收。
   - 人说的话（`message.user`）：序号 → 发的人（`by.id`）、是不是终端管理员（`by` 是外部身份、带 `owner`）；O-31 起另记引用的平台编号（`venue.reply_to`）、@ 了谁（`venue.mentions`）：平台工具从叫她做的那条取目标（「平台工具（一）」第 3 条）。
   - 开过的回合（`turn.started`）：开始的时刻（事件的 `at`），`triggers` 每一条的发的人。支线开的也算（O-36，下面「支线」）。
   - 主线在不在跑、这一轮回的是谁：`turn.started` 开了一轮，回的人是它 `triggers` 的发的人；`turn.joined` 带同一个回合编号的，并进它的 `triggers` 的发的人（不重）；`turn.ended` 这一轮完了。并进去的那一轮没再请求就结束的，核心接着开一轮，它的 `turn.started` 没有 `triggers`、`trigger` 是那条 `turn.joined` 的序号：照那条的 `triggers` 找回发的人，回合的触发的人（限流）、这一轮回的人（`venue.delivered` 的 `to`、续聊）都照它（O-23 下，「施工时定的」第 101 条）。
   - 她的回复（`venue.delivered`）：同一条线、同一轮（照 `(line, turn)` 认：支线的回合编号照子会话自己的序号数，会和主线的撞上，O-36）的几条并成一笔（`chat.md` 第三条的 `Reply`）：时刻取第一条的 `at`，回的人取并集。每一条的平台编号 `msg` 记下（第 4 条认「引用她」）。
   - 出站链要的（O-25 上，第 9 条）：每条人说的话另记平台编号（`venue.msg`）；主线这一轮她回的那一条：`turn.started` 的 `triggers` 的最后一条，`turn.joined` 并进来的换成它的最后一条（核心接着开的一轮照找回的那几条，同上），和核心记 `tool.call` 的 `by` 一个取法（`providers.md`「是谁要的」）；这一轮入队了的她的话的正文（O-25 中：`ext.im.venues.queued` 里 `kind` 是 `reply` 的那几段，照 `(line, turn)` 认是哪条线的哪一轮（O-36：`line` 是支线的记在那条支线上，支线已经去掉了的不记）；换了回合就清，晚到的上一轮的不算。桥入队记成了就先算进去，日志推来的同一段照正文认：这一轮已经有一样正文的不再加；桥重启照日志补，「出站队列」第 2 条）；最后一条人说的话、最后一条 `venue.delivered` 的序号。
   - 她被禁言到什么时候（O-25 中，「出站队列」第 7 条）：最后一条 `ext.im.venues.muted` 的 `until`；之后有 `unmuted` 的是没被禁言。
   - **支线**（O-36，施工单「要拍板的」第 1 条）：主线的投影里另记正在跑的支线，照分叉的先后，每条记：子会话编号、分叉点 `upto`、序号对照表（抄进去的每一条记一对「支线序号 → 主线序号」；`upto` 以内的序号两边一样，不用记）、这条线这一轮的回合编号、回的人、她回的那一条（存的是主线序号）、并进来的几条、这一轮入队了的正文、收到的最后一条。刚分叉、还没开轮的，回的人是分派给它的那个人。支线推来的（订阅子会话，第 1 条）照它自己的序号收，重的、更早的不收：`turn.started`、`turn.joined` 的 `triggers`（核心接着开的一轮照那条 `turn.joined` 找回，同主线）先照对照表换回主线序号，再算回的人、她回的那一条、开过的回合（进站链的 `turns`）、判过要回的哪一轮收了（第 11 条）；`turn.ended` 这一轮完了；`message.assistant` 交出这一刻群里的样子（第 9 条，`others`、`last_is_own` 照主线的人话算）；`session.sealed` 从投影里去掉。
   - 抄进支线用的人话（O-36，施工单「要拍板的」第 2 条）：推来的 `message.user` 原样留一份（字、图和文件块、`venue` 格、`by`、`cause`），留到用不着为止：比主线在跑的这一轮的开始、各条支线的分叉点里最早的那一个晚的留着；主线闲着、又没有支线的一条不留。
   - 别的不看。
3. **发的人是谁**（`Standing`）：照核心记下的这一条的 `by` 认（`chat.md` 第七条第 4 条）：群里外部身份带 `owner` 的是终端管理员；不是终端管理员、平台身份在 `im.whitelist`（握手交来的配置，推来新的就换、记一行 `INFO whitelist changed count=…`；O-27 以前键叫 `im.trusted`，日志写 `trusted changed`；字的列表，不是列表的当空的，列表里不是字的不要）里的是白名单成员；别的是别人。核心记下的那一条在 `session.send` 的回应以前就推到了（「先见结果，后见回应」）：桥判以前先把这个会话留着没办的推送收进投影（第 1、9 条那条路，她新说的话照样发），投影就到了这一刻。`session.send` 被拒的没有序号，不判；只有带的东西的照样有序号、照样判（`media_only`，第 6 条）。
4. **冲她来**（群聊内核的 `addressed`）：@ 了她（`mentions_me`）；引用的是她的消息（`reply_to` 在第 2 条记下的平台编号里）；正文（交给核心的那一份，@ 已经写成名字）去掉开头的空白以后，以场所规则 `keywords` 里的某一个开头。
5. **过进站链**（`Chain::builtin`）：`Inbound` 是群、`Said`（发的人、第 3 条、第 4 条）、正文；`Ctx` 的 `rate`、`sleep`、`allow` 照套到这个群上的场所规则（`Rate::read`、`Sleep::read`，没设的是空的），`turns` 是投影里触发的人全是终端管理员或白名单成员（照判的这一刻的 `im.whitelist`）以外的回合的开始时刻（没有 `triggers` 的照算），（支线开的也算，O-36），`notices` 照投影，`muted` 照投影：她被禁言到的时刻晚于此刻（O-25 中；O-23 上写死是假），`moderation` 是用着的违规词表和这个群的 `Params::base64`，`repeated` 照投影算（I-28，`projection/echo.rs`：投影里每条人话记正文的指纹，这一条之前首尾相接、隔得不超过这个群的 `inbound.repeat_window` 的同一句里有别人说的、判过了的（记下了放行的判断，或者正在问判官）就是复读，`chat.md` 第二条第 13 条；她正在回、判过要回的那个人再说的是跟进，不算复读，照跟进、顶替办；复读的只记下，判断的 `why` 写 `repeated`）；此刻照本机的钟，时区照本机此刻的偏移（同「群消息」第 6 条的 `asleep`）。`RecordOnly` 的只记下；`Notice`（限流满了冲她来的）回一句提示（第 7 条）；`Pass` 往下走。
6. **加值项和走哪条路**：`Facts`（场所、序号、`Said`、@ 了别人没有、引用的是不是别人的消息、没有字、只有带的东西）、进站链插的旗、投影里她的回复、她这时正在为谁跑一轮（投影里主线、支线忙着回的人，跟进用，I-21）、此刻、这个群的 `Params::chatty` 交 `conditions`；再照这个群的线路规程留下算数的条件、定走哪条路（第 10 条，O-23 下），看不看顶替也照它（第 11 条）。`Record` 只记下；`Commit` 开一轮；`Judge`、`ModerationOnly` 问判官（第 12、13 条），额度满了的不问（第 14 条）。没有字（`textless`）：正文的每一段都是空白或者合并转发、卡片的占位（`[forward]`、`[card]`），没有 @；带没带东西、带的什么都不看（O-37 改，原来是「正文空白、带的东西都是表情」，「施工时定的」第 79 条）；只有带的东西（`media_only`）：正文去掉首尾空白是空的、带了东西。判下来要回的（开一轮的、判官说回的、判不了照回的、顶替里接过去的）一律照群聊内核的 `dispatch` 分派（O-36，第 7 条）：`Lines` 照投影（主线在跑的是 `Busy`、回的人照第 2 条，闲着的是 `Idle`；每条支线同理，第 2 条「支线」），`parallel` 照套到这个群上的场所规则（出厂的群是 1，没设的是 0）。O-23 上只有主线、不调 `dispatch`（「施工时定的」第 74 条，O-36 作废；`discipline` O-23 下看了，第 75 条作废）。
7. **记判断、做**：每判一条先记 `events.append {session, kind: "ext.im.chat.decided", body}`（命令编号是这条消息的命令编号加 `/decided`；几条一起判的照最后一条的拼，第 11 条），再做（`chat.md` 第七条第 4 条：桥保证先记判断、再开回合）。要问判官的等判官回来、算完分才记（第 13 条）：
   - 回：照第 6 条的分派做（O-36；原来一律 `session.respond {session, to: 判的那几条的序号}`、不带事实），命令编号加 `/respond`：
     - 覆盖打断重来（施工 I-21）：顶替接过去的（第 11 条），回前一条的那条线（主线或者开过轮的支线）这一轮还一段话都没入队的，`session.interrupt {session: 那条线, queued: "keep"}`，再照这几条开一轮：主线 `session.respond`，支线照 `JoinLane` 先抄再 `respond`；`to` 只交新的这几条（核心不让当过触发的再当，`already_answered`），事实「你只回这几条」写全（前一轮的和新的）。核心说没在跑的（刚好说完）照下面分派。成了记一行 `INFO turn interrupted for a supersede venue=… message=… line=…`。2026-10-21 项目主人：「相当于在终端里发错了、打断重新编辑再请求」。
     - `StartMain`：`session.respond {session: 主线, to: 判的那几条的序号, facts}`，`facts` 是一块「你只回这几条」（下面「事实」）。
     - `JoinMain`、`Queue`：`session.respond` 主线，带一块「你只回这几条」，写并进来的那几条；正在跑一轮的核心并进去（`turn.joined`）。`Queue` 不另排队：核心在下一步的边界并进来，那一轮没再请求就结束的核心自己接着开一轮，效果和 `JoinMain` 一样。
     - **排着的出队**（I-16 起 `Queue` 照旧版排在桥里、主线这一轮 `turn.ended` 再开，`waiting.rs`；I-59，2026-10-27 群里撞到她一句话 @ 了两个人）：出队以前先把这个群留着没办的推送收进投影（`catch_up`）。主线这一轮结束时核心可能已经照它排着的（同一个人的追问，`JoinMain` 交给核心、这一轮没再请求就结束了）接着开了下一轮，`turn.started` 还在推送里没收，不收就当主线空着交上去，核心把排着的人并进别人那一轮。收完照分派：又是 `Queue` 的放回队头（记 `INFO queued reply still waiting`），等下一轮结束。守着它的：`tests/lanes_waiting.rs`（排着的人单开一轮、不和别人同一轮；测具压不出那个时序：Lines 压着的请求里追问的总被核心并进同一轮，见施工单）。
     - `JoinLane`：判的几条里比那条支线的分叉点晚、还没抄进去的照先后抄进去（下面「抄」），再 `session.respond {session: 支线, to, facts}`，`to` 是这几条在支线里的序号（分叉点以内的照主线序号，抄进去的照对照表）；`facts` 同 `JoinMain`。
     - `Fork`：`session.fork {session: 主线, seal_after: 1}`（命令编号加 `/fork`），回应的 `session`、`upto` 记成一条新支线、回的人是这个人，订阅它（第 1 条）；把留着的人话（第 2 条）里比 `upto` 晚的照先后抄进去（`upto` 以内的已经在支线的底子里，`respond` 直接写主线序号，核心认，`session/fork.md`「继承来的旁听」）；最后 `session.respond {session: 支线, to, facts}`，`facts` 是一块「你只回这几条」。成了记一行 `INFO lane forked venue=… message=… lane=… upto=…`。分叉被拒的（照说不会）记一行 `WARN lane not forked venue=… message=… reason=…`，照 `Queue` 办。订阅不上、`respond` 被拒的支线当场从投影里去掉、退订：开不了轮的支线核心不会封存（「施工时定的」第 227 条）。
     - **抄**（`chat.md` 第七条第 1 条；被拒的记一行 `WARN copy refused session=… lane=… reason=…`，`respond` 里就没有这一条，一条都换不出来的记 `WARN nothing to respond on the lane` 不开）：`session.send {session: 支线, text, as, venue, attachments?}`，命令编号是那一条的命令编号（`cause`）加 `/branch`：`text` 是那一条的字块接起来，`as` 照原来那个人（`{external: by.id, role: by.role}`，`by.trusted` 的另写 `trusted: true`，I-286），`venue` 照原样抄、加上 `ambient: true`，图、文件块照原样写进 `attachments`（`blob`、`name`、`media_type`）。回应交回的序号记进对照表。
     - **事实**（18 第八节「要守的三条」第 2 条；施工 I-21 改）：`{kind: "another-line", text}`，`text` 照`im/data/facts/another-line.txt` 填（给模型看的字，登记在 `docs/ledger.md`；桥起来时和出厂数据一起读、查过字段，「场所规则和出厂数据」第 2 条）：`msgs` 是这一轮回的几条的平台编号（`venue.msg`，就是近况那一行的 `msg=`），照先后写成 `msg=1, msg=2`；一条平台编号都没有的不带。开轮、并进各一块。不列别人的编号：别的线在回、排着、在判、判官定了不回的，「别的另有安排」都是真话；列出来说「不归你」的反倒引她去 @ 那些人（施工 I-21 实验，数见登记簿）。原来（O-36）只在有别的线在回时带、写别的线在回哪一条：主线开轮时另几条往往还在判，一条也列不出来，几个人同时叫她 6 轮全有把别人的题一起答的。出厂的样子： 施工 I-290 曾把这一块的原字也接进每一步请求的尾巴，施工 I-293 撤回：尾巴每一步都在最后，她发完一条下一步还读到「你在回这条」，当成没回完接着发（12-04 算卦那一条一轮发了三条）；只在开轮时记一次、之后照原样带着（`docs/ledger.md`）。

       ```
       <another-line>You are replying to msg=1708423305, msg=1708423307 only. Other messages are handled separately.</another-line>
       ```

     - 支线刚好封存了（抄、`respond` 回 `session_sealed`）：当它已经不在，先把留着的推送收进投影（封存的那一条在里面，支线跟着去掉），重新分派一次，只重来一次；再被拒的照下面别的拒绝记。

     - **直接叫她**（I-286，核心 SEC-9，2026-12-03 项目主人定）：没问判官就定了回、发的人是终端管理员或白名单成员、条件里有冲她来（第 4 条：@ 她、以触发词开头）的，`respond` 写 `direct: true`（`Decision::direct`，禁言时排着的照排下时定的）；核心看 `to` 里全是可信的人（主人本人、`by.trusted`），这一轮照会话的级别跑、不关进沙盒。判官判的、戳一戳、续聊、看一眼、定时开的不写；群主、群管理员不算。白名单成员说的话（群消息、私聊、补来的、抄进支线的）`as` 都写 `trusted: true`，主人本人核心照对应表认，不写。验：核心运行日志 `INFO turn trust … why=owner|trusted|member|judged|unprompted`。

     成了记一行 `INFO respond asked venue=… message=… session=…`（`session` 是开在哪条线，O-36），主触发是冲她来、续聊的贴表情（O-25 下，「贴表情」）；回 `already_answered`、`not_ambient` 的不再开，记一行 `INFO respond refused venue=… message=… reason=… messages=…`（`data.messages` 是那几条）；别的拒绝记 `WARN`。`events.append` 被拒的（照说不会）记 `WARN event not appended session=… kind=… reason=…`。
     开了的那一轮没走完（I-275，`failed.rs`）：主线、支线、私聊推来的 `turn.ended` 不是 `completed` 的，记一行 `WARN turn failed venue=… session=… turn=… reason=… class=… error=…`（`class`、`error` 是这一轮最后一次出错的 `model.called` 的分类和原话，原话截到 300 字、去换行；人打断的、重启接着干的记 `INFO turn stopped`）。群里桥起来时补来的旧事件不记。只记运行日志，界面、平台里都不出（2026-11-23 项目主人定：「这个没法提醒」）。
   - 提示：O-47 去掉（2026-10-17 项目主人定：QQ 里不发限流提示），限流满了冲她来的只记下。
   - 只记下：不再做什么。

   `body` 的格（「施工时定的」第 76 条，O-23 下多 `discipline`、`supersede`、`judge`、`score`，第 97 条）：

   | 格 | 什么时候有 | 是什么 |
   |---|---|---|
   | `msgs` | 都有 | 判的是哪几条：序号的列表，照先后；顶替重判的几条一起（第 11 条） |
   | `standing` | 都有 | 第 3 条：`admin`、`whitelisted`、`member`（O-27 随叫法改，以前的日志里是 `owner`、`trusted`，「施工时定的」第 148 条） |
   | `inbound` | 都有 | 进站链的结果：`pass`、`record_only`、`notice` |
   | `why` | `record_only`、`notice` | `asleep`、`muted`、`not_allowed`、`rate_limited` |
   | `flags` | 插了旗的 | 进站链插的旗，照先后：`moderation` |
   | `discipline` | `pass` | 线路规程：`chatty`、`when-called`、`wake`、`every-message`（第 10 条） |
   | `conditions` | `pass` | 算数的条件（照线路规程留下的，第 10 条），照插槽的先后，每个 `{kind, bonus}`；`kind` 是 `direct`、`continuation`、`followup`、`after_speaking`、`moderation`（I-88 删抽样以前还有 `probability`）。顶替的是合起来的（第 11 条）。一个都没有是空的列表 |
   | `supersede` | 顶替了的 | `{"inherit": 序号}`：接过那一条，不再判；`{"rejudge": 序号}`：放下那一条在判的，几条一起重判（第 11 条） |
   | `route` | `pass` | 走的路：`record`、`commit`、`moderation_only`、`judge`；接过去的是 `commit` |
   | `judge` | 走 `judge`、`moderation_only` 的 | 问判官的那一次：`mode`（`reply`、`moderation_only`）；问了的另有 `tries`（问了几次）、`millis`（从交给判官到有结果的毫秒数，排队也算）、`model`（回答的那一家和模型，`<供应商>/<模型>`；一次都没回的没有）；读出来了的是 `answer`：`scores`（五维，照相关、意愿、社交、时机、连贯）、`should_reply`、`to_bot`、`severity`（没查的没有）、`reason`；判不了、没问的是 `unjudged`：`rate_full`（额度满了，没问，第 14 条）、`queue`（排队等不到）、`timeout`（等不到回答）、`refused`（核心拒了，`detail` 是原因码）、`unreadable`（读不出，`detail` 是 `no_object`、`no_severity`、`dimension:<五维的名字>`） |
   | `score` | 判官的回答读出来了的 | 算分的每一项：`raw`、`adjust`、`bonus`、`lift`、`threshold`、`total`、`reply`（`chat.md` 第三条的 `Score`；只查违规的数都是 0，`reply` 只看违规） |
   | `outcome` | 都有 | 结论：`deferred`（O-50：判了要回、她这时被禁言着，排着，「禁言」第 3 条）、`reply`（回；判不了、主触发是冲她来的照回也是，这时 `judge` 里是 `unjudged`、没有 `score`，第 13 条，O-37）、`record`（只记下，别的判不了的也是；O-47 起限流满了冲她来的也是）。原来的 `notice`（回一句提示）O-47 去掉，旧日志里的照读 |

   例子：终端管理员 @ 她，`{"msgs": [12], "standing": "admin", "inbound": "pass", "discipline": "chatty", "conditions": [{"kind": "direct", "bonus": 0.3}], "route": "commit", "outcome": "reply"}`；限流满了别人第二次叫她，`{"msgs": [15], "standing": "member", "inbound": "record_only", "why": "rate_limited", "outcome": "record"}`；别人 @ 她、判官说回，`{"msgs": [20], "standing": "member", "inbound": "pass", "discipline": "chatty", "conditions": [{"kind": "direct", "bonus": 0.3}], "route": "judge", "judge": {"mode": "reply", "tries": 1, "millis": 812, "model": "deepseek/deepseek-flash", "answer": {"scores": [8, 7, 5, 6, 7], "should_reply": true, "to_bot": true, "severity": 0, "reason": "…"}}, "score": {"raw": 0.68, "adjust": 0.2, "bonus": 0.3, "lift": 0.0, "threshold": 0.8, "total": 1.18, "reply": true}, "outcome": "reply"}`；她刚说过话、有人接一句，判官两次都回得读不出，`"conditions": [{"kind": "after_speaking", "bonus": 0.1}]`、`"judge": {"mode": "reply", "tries": 2, "millis": 2410, "model": "deepseek/deepseek-flash", "unjudged": "unreadable", "detail": "no_object"}`、`"outcome": "record"`；同样读不出的换成别人 @ 她，`conditions` 是 `direct`、`outcome` 是 `reply`。运行日志每判一条记 `INFO chat decided venue=… message=… outcome=…`，判不了的另记 `INFO not judged venue=… message=… why=…`；判官的理由、消息的原文不进运行日志。
8. **重发的不再判**：`session.send` 回的序号在收这个会话留着的推送以前就已经在投影里了（平台重发、桥重启以后 NapCat 又推了一遍）：不判、不记，一条消息只判一次（「施工时定的」第 78 条）。
9. **她的回话发回群里**：群会话推来的 `message.assistant`（支线推来的也是，交给主线的投影，照那条支线算这一刻的样子，O-36），序号大于第 1 条的 `upto` 的，取 `text` 块依次接起来（同「怎么走」第 10 条），先过出站链、再发（O-25 上；O-23 上照纯文本拆段就发）。这一轮她调过 `skip_reply` 的不过链、不发（O-26，「提供者和不说话」第 3 条）。
   1. **过出站链**：`OutChain::builtin().judge(outgoing, &ctx)`（`chat.md` 第五条）。`outgoing` 是 `{text, images: []}`（她的图随后面的步子）。`ctx` 照第 2 条的投影填：
      - `sent`：这一回合已经入队的：投影里那条线这一轮入队了的她的话的正文（第 2 条；O-25 中，「施工时定的」第 112 条）。
      - `target`：本来想要引用她回的那一条、@ 发它的人（第 2 条：这一轮几条触发的照最后一条，施工单「要定的」第 1 条）；那一条没有平台编号的不引用，发的人解不出号的不 @；这一轮没有她回的那一条的（回报、定时开的一轮）两样都是假。她回的那一条后来有别人跟着说了同一句的（I-28，投影的 `echoed`，「群里怎么叫她」第 5 条的指纹）两样都是假：回的是一串复读，不是哪一个人（2026-10-23 项目主人定）。
      - `since`：`others` 是她回的那一条以后（照序号）来的人说的话里不是那个人说的有几条（她的话不是 `message.user`，本来就不算）；`elapsed` 是本机此刻减那一条的 `at`，毫秒；`last_is_own` 是她发出去的最后一段的序号比最后一条人说的话的大：她的一段照她说它的那条 `message.assistant` 的序号（照 `venue.delivered` 的 `turn` 认是哪一轮说的；记着最近 8 轮各自最后说话的序号，上一轮的回执晚到、下一轮她已经说了话的也认得出，I-74），这个群的日志里没有那一轮她说的话的（主线发来的）照 `venue.delivered` 自己的序号。施工 I-64 起（2026-10-28 项目主人：隔了好几条却不引用）另记她把一段交给 NapCat 的那一刻收到的最后一条人话的序号，不晚于它的人话都排在她前面：打字停顿（I-49、I-58）、排队那几秒里进来的人话，群里在她前面；原来照 `message.assistant` 算成在她后面，下一句判成「最后一条不是她的」、不引用。带不带引用、@ 也挪到交给 NapCat 的那一刻照那时的 `since` 再定（`outbound.rs` 的 `relead`，记 `INFO reply aimed venue=… quote=… mention=… others=… last_is_own=…`）：写好那一刻她前一句可能还排着没发。她自己挑了引用、@ 的（I-31、I-45）照她挑的，不重定。同一轮她自己先发的（表情包、前一次回复的字）照样算「群里最后一条是她的」：她连着说，引用分清回谁（`projection/aimed.rs`、`sending/aiming.rs`）。没有她回的那一条的，`others`、`elapsed` 是 0。
      - `outbound`：这个群此刻套出来的 `Params::outbound`（`quote_after`、`mention_after`、`min_bigrams`、`similar`、清理的名单，`chat.md` 第八条）。
   2. **丢了的**（`Out::Drop(why)`）：不发，运行日志记一行 `INFO reply dropped venue=… why=… chars=…`（`why` 是 `leaked`、`blank`、`aside`、`repeated`），不记原文；她的话后面被清理去掉了模型多吐出来的下一轮的（施工 I-214，`chat.md` 第五条「怎么走」第 2 条），另记一行 `WARN next turn cut kept=… cut=…`（留下、去掉的字节数），前面留下的照常发；不入队、不另记事件（「施工时定的」第 107 条）。还没过链就不知道发到哪的（日志里认不出机器人号、那个场所还没来过消息）记 `WARN reply dropped session=… why=unknown_peer chars=…`，也不记原文（O-32 补）。
   3. **发的**（`Out::Send { outgoing, target }`）：`outgoing.text` 照这个群的 `Params::split_chars` 经 `split` 拆开（O-47 起不转纯文本），一段一条入队（「出站队列」，O-25 中），照先后 `send_group_msg` 放进收进这个群的那个机器人号现在的连接的写队列（没连着、她被禁言的排着；拆出来是空的不发）。实际要带引用、@ 的，只带在第一段（施工单「要定的」第 2 条）：`message` 是 `[{type: "reply", data: {id: "<那一条的平台编号>"}}, {type: "at", data: {qq: "<号>"}}, {type: "text", data: {text: " "}}, {type: "text", data: {text: <这一段>}}]`，不带的那一样不写它的段（空格那一段跟着 @）；后面几段只有字（「施工时定的」第 108、109 条）。
   4. **记**：NapCat 回了成功的，照放进写队列的先后（不照 NapCat 回的先后，「施工时定的」第 84 条）记 `events.append {kind: "venue.delivered", body: {line, turn, to, msg, text, images: []}}`：记在主线的日志里，`line` 是她说这一段的那条线的会话编号（主线，或者支线，O-36），`turn` 是那条线的回合编号，`to` 是那一轮回的人（第 2 条），`msg` 是 NapCat 回的 `message_id` 写成十进制的字，`text` 是这一段（不带引用、@）；命令编号自己编。回的里没有 `message_id` 的记一行 `WARN delivered without a message id`，不记。核心照 `venue.delivered` 认出哪些话不重复渲染（`venues.md`「桥记的事件」）。失败的记 `ext.im.venues.failed`（「出站队列」第 4 条）。
10. **线路规程**（O-23 下；场所规则的 `discipline`，18 第七节那张表）：照套到这个群上的规则，没设的照 `chatty`（「施工时定的」第 88 条）。

    | 线路规程 | 算数的条件 | 顶替（第 11 条） | 走哪条路 |
    |---|---|---|---|
    | `chatty` | 全部 | 看 | 群聊内核的 `route`：没条件只记下，终端管理员、白名单成员冲她来开一轮（白名单成员 O-27），只有违规旗判官只查违规，别的判官打分 |
    | `when-called` | 冲她来、续聊、违规旗 | 看 | 只有违规旗的判官只查违规（`moderation_only`），严重程度够了才回；别的有条件的开一轮；没有的只记下 |
    | `wake` | 冲她来、续聊、违规旗：「回复以后一小段时间内不用再叫」照续聊算，她刚回过的人在续聊的窗口里接着说（「施工时定的」第 89 条） | 不看 | 同 `when-called` |
    | `every-message` | 冲她来、续聊、刚说过话、违规旗（只记进判断，不定走哪条路） | 不看 | 有字的开一轮（违规旗不改它）；只有带的东西（`media_only`）的只记下 |

    不是 `chatty` 的不打分。违规关键词只能把判官拉起来，不能直接定违规（18 第七节「违规审核」）：`when-called`、`wake` 里只有违规旗的照 `chatty` 的只查违规问判官，和别的条件一起的照原来的走（冲她来照开）；`every-message` 有字的本来就回，违规旗不改它（「施工时定的」第 90 条）。给她看的那句预检结论另起一小步（施工单「要定的」第 3 条）。私聊不走这里：每一条都开回合（「怎么走」第 6 到 8 条），`discipline` 写什么都一样。
11. **顶替**（O-23 下；群聊内核的 `supersede`，`chat.md` 第四条）：线路规程看顶替的，拿这一条的 `Facts`、算数的条件、这个群还没回完的（`Pending`）、此刻、这个群的 `Params::supersede_window`（出厂 7 秒）问它。
    - **还没回完的有两种**。`Committed` 照日志投影（`chat.md` 第七条第 4 条）：判断的 `outcome` 是 `reply` 的那几条（`msgs`：最后一条是 `msg`，前面的是 `absorbed`），发的人、时刻是最后一条 `message.user` 的 `by`、`at`，条件照判断的 `conditions`；收了它的那一轮（`turn.started.triggers`、`turn.joined.triggers` 里有它；支线的照换回的主线序号认，照 `(line, turn)` 认是哪条线的哪一轮，O-36）`turn.ended` 了就回完了，还没进哪一轮的照旧算（「施工时定的」第 91 条）。`Judging` 只在桥的内存里：交给判官时记下，判官回来、被放下时拿掉；桥重启就丢，不补判（窗口只有 7 秒）。
    - `None`：照第 10 条自己走。
    - `Inherit`：不再判。记判断（`supersede: {inherit: 那一条}`、合起来的条件、`route: commit`、`outcome: reply`），照第 7 条 `session.respond {to: [这一条]}`：她收了那一条的这一轮还在跑的，核心并进去（`turn.joined`），下一步就听到。
    - `Rejudge`：放下那一条在判的（桥这边拿掉它，那一次判官请求不取消，回来的回答丢掉，施工单「要定的」第 1 条），几条一起照合起来的条件走路（第 10 条）：要问判官的一起问（第 12 条，`Judging` 的 `msg` 是这一条、`absorbed` 是前面几条），开一轮的 `session.respond {to: 这几条}`；记判断时 `msgs` 是这几条、`supersede: {rejudge: 放下的那一条}`。
12. **问判官**（O-23 下）：交给一个另起的任务（`judges.rs`、`ask.rs`），跟核心的那一头接着办别的消息；任务经并着发的调用口（`core/caller.rs`）调核心，不等那一头手上的事。请求里带「她已经决定要回、还没回完的」几条（I-28，`Ask.answering`，`chat.md` 第六条第 2 条）：投影里判过要回、还没回完的（第 11 条的 `committed`，这一次在判的不算），名字照那一条记下的群名片（没有的写号），正文的开头照投影留的最近 200 条人话（每条最多 60 个字符）。
    1. **排队**：全局最多同时问 `bridge.json` 的 `judge_concurrency` 个（出厂 4），名额满了排队，最多等 `judge_queue_seconds`（出厂 15 秒），等不到的当判不了（`unjudged: queue`），不重试。一个名额占到这一次问完：重试接着占着；被放下的那一次照样等到回答才放（「施工时定的」第 95 条）。
    2. **群聊记录**：`venue.records {session, msg: 判的最后一条, count, grow?}`，`count` 是这个群的 `Params::judge.records`（1 到 100，和核心收的一样，`chat.md` 第八条，「施工时定的」第 93 条）；`grow` 是 `count` 的两倍（施工 I-22，生长窗口：核心把起点对齐到步长、往后追加，判官的前缀不变、缓存接得上），和 `count` 加起来超过 100 的截到 `100 − count`，截成 0 的不交。被拒的当判不了（`refused`，`detail` 是原因码），不重试。几条一起判的，前面几条在记录里（「施工时定的」第 92 条）。
    3. **拼请求**：`Ask { persona, records, current, decoded, mode }`。`persona` 是这个群会话所用的人格的说明（O-23 补，2026-10-09 项目主人定：判官也带人格，给一个开关，默认开）：
       - 哪一个人格：第 1 条记下的订阅回应的 `persona`；没有的（无人格）不带。这个群的 `Params::judge.persona` 是假的（场所规则写 `judge = { persona = false }`，`chat.md` 第八条）也不带、不读。不带的是 `None`，那一段整个不出现。
       - 原文：拿到群聊记录以后读 `persona.read {"persona": <编号>, "prompt": "persona"}` 的 `text`：属主那几层叠好的、现在文件里的那一份，不是会话快照里冻着的（施工单「不做什么」第 1 条）。`text` 是 `null` 或空的（这个人格没写人设）不带。
       - 读到的记 `bridge.json` 的 `judge_persona_seconds`（出厂 60 秒），几个问判官的任务共用：这段时间里同一个人格不再读，人格改了判官最多晚这么久看到（「施工时定的」第 103 条）。
       - 读不到的（核心拒了：人格删了、写错了、读出错）：这一次不带，运行日志记一行 `WARN persona not read`（`session`、`persona`、`reason`），照样问判官；不记下，下一次再读。核心断开了的，这一次问判官的任务交回空的（同 `venue.records`）。

       `decoded` 是判的几条的正文用换行接起来交这个群的 `Params::base64` 的 `Base64::reveal`；`mode` 照走的路（`judge` 是 `Reply`，`moderation_only` 是 `ModerationOnly`）。`request(&判官的说明, &ask, &这个群的 Params::chatty)` 拼成两条，写成 `messages: [{role: "system", text}, {role: "user", text}]`。
    4. **调**：`model.call {purpose: "judge", model 或 side, max_tokens, messages}`：`model` 照 `Params::judge.model`；没写的写 `side: "judge"`、`session: <群会话>`（I-42，核心 Q-3：清单 `[[side]]` 登记的旁路请求，档位 lite，池空了、都不行的退到这个会话的模型）；`max_tokens` 照 `Params::judge.max_tokens`。每一次最多等 `Params::judge.timeout`（只查违规的 `moderation_timeout`），等不到的不再等（核心那边照样做完，回来的回应丢掉）。判不了的（等不到、核心拒了、读不出，第 13 条）再问，最多再问 `Params::judge.retries` 次，记进判断的是最后一次的为什么（「施工时定的」第 94 条）。
    5. **判官的说明**：`im/data/judge/` 的十三份，桥起来时和出厂数据一起读、查过（「场所规则和出厂数据」第 2 条）。
13. **读回答、算分**（O-23 下）：回应的 `text` 交 `read(text, mode, Params::judge.reason_chars)`，读不出的（`Unreadable`）当判不了。判官回来了，被放下的（第 11 条）不再理；没被放下的先把这个会话留着的推送收进投影（同第 3 条），读出来了的拿合起来的条件、投影里她的回复、判官回来的这一刻（冷静照这时的近期发言量）、问判官时套的那一份 `Params::chatty` 交 `score`：`reply` 是真的回，假的只记下（第 7 条）。判不了的：主触发（合起来的条件的，`chat.md` 第三条第 7 条）是冲她来的照回，照第 7 条开一轮、贴表情；别的照不回算，只记下（18 第七节；冲她来的照回 O-37 改，2026-10-11 项目主人看了回放定，照旧版，「施工时定的」第 219 条）。`judge.unjudged` 都写为什么（「施工时定的」第 100 条）。
14. **额度满了**（O-23 下；群聊内核的 `rate_full`，`Ctx` 同第 5 条）：这段时间不问判官：要问判官的只记下，`judge` 只有 `mode` 和 `unjudged: rate_full`。进站链已经把别人挡下了，走到这里的是终端管理员和白名单成员：冲她来的不过判官、照回（白名单成员 O-27 起，「施工时定的」第 98 条），没冲她来的只记下。

**自主循环**（原名「时不时看一眼」，I-239 改名；I-89 上、下，2026-11-02；设计 05）：名单里的群、有私聊卡的私聊开着规则的 `glance`（卡片「自主循环」，群里也能用 `/loop`、`/loop off` 开关，群卡、私聊卡、会话默认值有，两张「其他」没有），隔一阵她自己看一眼上次以后的新消息，说不说话她定。纯逻辑在 `src/glance.rs`（定时里存的那一份、对账、挑新消息），接线在 `src/core/route/glance.rs`。不占编号。

1. **计时用核心的定时**：每个开着的群一个一次性定时（`schedule.add`，`when.at`，`target` 是 `{"package": {}}`），`prompt` 是一份 JSON `{venue, after, seconds}`：哪个场所、上次看到哪一条（主线序号）、这一次的间隔。到点核心推 `schedule.fired`，原样交回，桥不另外记状态。
2. **对账**：起来订阅完、卡片存了以后（`cards.save`、`cards.save_one` 这几处标一下，主循环办完一件后对）列自己建的定时（`schedule.list`）：认得的群（这时有会话的）不该看的删掉，同一个群多的删掉，读不出的删掉；不认得的留着（列会话没成、还没来过消息的不误删，到点照开关查）；该看却没有的新建，从此刻往后 `glance_seconds`，`after` 是这时收到的最后一条（打开以后来的才算新的）。头一回找到会话的群另补一个。核心停着、桥没连着时到点的一次性定时核心直接删掉，靠对账补回来。一个群都不该看、也没记着等着的定时的不问核心（先前留下的到点照开关查，什么都不做就没了；只认协议的假核心不答 `schedule.list`，问了会卡住主循环）。运行日志 `INFO glances reconciled armed=… cancelled=… added=…`。
3. **到点过一道**：开关关了的、不在名单里的什么都不做（`glance off`）；睡着的顺延到睡觉时段结束（`glance after sleep`，照场所规则的 `sleep` 算醒的时刻）；主线或支线正有一轮在跑的等那一轮结束再过一遍（`glance after turn`）；上次以后没有没当过一轮触发的新消息的不请求模型，照这一次的间隔再排（`glance quiet`，调试级）；都不是的照新消息开一轮（`session.respond` 的 `to`，晚于 `after`、没当过触发的，多了留最后 64 条），看一眼的那一句接在这一轮请求的最末尾、说话方式那一句后面（`session.respond` 的 `tail`，`data/tail/glance.txt`，登记簿登记；I-243 起，原来是新消息前面的一块事实 `glance`，回放比较开口少、会引用，不进历史），记 `INFO glance opened venue=… count=…`。开不成的照间隔再排。「当过触发」照投影：开轮、并进一轮的 `triggers` 里有它（`Speaker.answered`）。
4. **看一眼那一轮结束了**（群的主线、私聊的 `turn.ended`）：她没定下一次的照 `glance_seconds` 再排，`after` 是开轮那一刻收到的最后一条；排着的先开，等着这一轮的那一次再过一遍。
5. **私聊**（I-89 下，项目主人 11-02 定）：到点不看有没有新消息，闲着就开一轮，`to` 是空的、只带那块 `glance` 事实（核心 O-64），她决定要不要主动开口；正有一轮在跑的（照推来的 `turn.started`、`turn.ended` 记）等它结束。私聊的会话另记一份（起来时列出来的、头一回找到的），换白名单、存卡片时不忘。
6. **她定下一次**（I-89 下）：驱动的工具 `qq_glance {minutes}`（私聊、群都给，`access` 是 `read`，登记簿登记），挂场所插件 `im-glance`（不是真的软件包）：桥只对开着看一眼的场所告诉核心它开着（`venue.plugins`），别的场所的工具表里没有。`minutes` 小于 1 的当 1、不设上限；交给宿主（`Effect::Glance`）删掉等着的定时、照它建新的，答 `glance-set`（`Next look in {minutes} min.`）。看一眼那一轮里调了的，结束时不再照出厂的间隔排。
7. **建定时**：从此刻往后的时刻写成 `2026-11-02T01:17:45.003Z` 的样子；建不成的记一行 `WARN glance not armed venue=… reason=…`，成了的 `INFO glance armed venue=… schedule=… at=…`。

**守着它的**：`src/tools/glance/tests.rs`（驱动：`minutes` 整数、字写的整数照收，小于 1 当 1、不设上限，没写、不是整数的报错）；`src/glance/tests.rs`（定时里那一份读得回、别的写法读不出；对账留每个群头一个、删多的和认得却不该看的、不认得的留着、补没有的；新消息只算晚于上次、没当过触发的，多了留最后 64 条）；`tests/glance.rs`（真核心拉起真桥、假 NapCat，`glance_seconds` 改成 2 秒，经网页的样子存卡片）：打开以后来的一句到点开一轮、带 `glance` 事实、她的话发回群里，再到点没有新消息不开，又来一句开第二轮，关掉以后对账删掉定时、再来的不看；睡着的到点顺延到醒、不开；白名单成员的私聊打开以后到点没有新消息也开一轮、带事实，她调 `qq_glance` 定 60 分钟、再说一句，那一轮结束不再照两秒排。测试的核心照生产开定时（`start_schedules`）。

**出站队列**（O-25 中，2026-10-09；施工单「要定的」六条照推荐定：排着的 60 秒过期、放 `bridge.json`，全员禁言不认，桥重启时入队了没结局的不补发（O-32 起没入队的、期限以内的补发，第 6 条），私聊不记 `venue.delivered`，去重入队记成了就算上，禁言的复查随 quirk 那一步；18 第十节、Q15）：她要说出去的一切先记账再发，像邮件系统的队列。排着、过期、禁言到期、回应算成什么是纯逻辑（`route/queue.rs`），入队、交出去、记结局的在 `route/sending.rs`，禁言、解禁在 `route/muted.rs`（「施工时定的」第 116 条）。不占编号（「施工时定的」第 57 条）。

1. **什么要入队**：群里她的话（「群里怎么叫她」第 9 条：过了链、拆好的每一段；长文画成的每一页，「长文」）、命令回执和被拒的那一句（「斜杠命令」第 2、4 条，群里、私聊的都是）；私聊她的回话（「怎么走」第 10 条：拆好的每一段）。出站链丢了的不入队（「施工时定的」第 107 条）；回执、提示去掉首尾空白，空的不入队。
2. **入队**：`events.append {session, kind: "ext.im.venues.queued", body}`，命令编号：提示照「群里怎么叫她」第 7 条加 `/queued`，别的自己编。`body`：

   | 格 | 什么时候有 | 是什么 |
   |---|---|---|
   | `kind` | 都有 | `reply`（她的话；长文画成的第一页也是，另带 `blob`，O-59 上；打成合并转发的另带 `forward: true`，O-59 下）、`receipt`（回执、被拒的那一句）、`image`（她发出去的图，O-51，「发图」第 2 条；长文画成的第二页起也是）；`notice`（限流提示）O-47 起不再写，旧日志里的照读、不算什么 |
   | `text` | 都有 | 要发的这一段（不带引用、@） |
   | `line`、`turn` | `reply` | 她说这一段的那条线的会话编号（主线或者支线，O-36：支线的那几段也记在主线的日志里、排在主线的队里）、那条线的回合编号 |
   | `reason` | `notice` | `rate_limited` |

   例子：`{"kind": "reply", "text": "看完了。", "line": "01a0d78c-…", "turn": 42}`、`{"kind": "notice", "reason": "rate_limited", "text": "这会儿叫的人太多了，过几分钟再来吧。"}`、`{"kind": "receipt", "text": "已全部停止。"}`。记成了（回应交回序号）才往下走：她的话这时就算进这一回合已经入队的（群里先算进投影，私聊记进桥内存里的 `Spoken`；去重照它，「群里怎么叫她」第 2、9 条，「怎么走」第 10 条，「施工时定的」第 112、113 条）。核心拒了的（照说不会）记一行 `WARN event not appended`，不发；核心断开了照第 11 条桥停下。本机的钟读不出的（照说不会）记一行 `WARN clock not readable, reply dropped`，不入队。
3. **发**：一个场所会话一条队，先进先出。门开着（这个群没被禁言，第 7 条；收进这个会话的那个机器人号连着：照会话记着的平台找那个平台连着的号，I-70 上，不拿别的平台的号顶）的照入队的先后交 NapCat：一段一段放进那个号现在的连接的写队列，前一段放进去了才放下一段，等回应交给别的任务（「施工时定的」第 10、84 条）。门关着的排着，运行日志记一行 `INFO reply waiting venue=… why=muted|disconnected chars=…`。什么时候再看一遍排着的：入队以后；机器人号连上了（`Event::Connected`，「怎么走」第 2 条）；记下禁言、解禁以后；到了最早的过期时刻、禁言到期的时刻（第 8 条）。看的时候先把过期的记了，再照先后交门开着的（「施工时定的」第 123、125 条）。
4. **结局**：照放进写队列的先后交回来（第 84 条）。NapCat 回了成功的，运行日志一行 `INFO reply sent venue=… chars=…`；群里她的话记 `venue.delivered`（「群里怎么叫她」第 9 条第 4 项），群里的回执回了编号的过几秒撤回（「斜杠命令」第 7 条），提示、私聊的不再记。没成的记 `events.append {kind: "ext.im.venues.failed", body: {queued, why, detail?}}`（命令编号自己编；`queued` 是入队那一条的序号），运行日志一行 `WARN reply not sent venue=… why=… chars=…`：

   | `why` | 什么时候 |
   |---|---|
   | `rejected` | NapCat 回了，`status` 不是 `ok`：`detail` 是它的 `message` 去掉首尾空白、截到 200 个字符，空的不写 |
   | `timeout` | 等了 `call_timeout_seconds`（带图的 `send_media_seconds`）还没回 |
   | `disconnected` | 写不进（那个号的连接正在断）、等的时候连接断了 |
   | `expired` | 排着，过了期限（第 5 条） |

   例子：`{"queued": 57, "why": "rejected", "detail": "发送失败"}`、`{"queued": 61, "why": "expired"}`（「施工时定的」第 120 条）。她的话没成的，记了 `failed` 再退信（O-25 下，「退信」）。
5. **过期**：入队以后过了 `bridge.json` 的 `queue_expire_seconds`（出厂 60）还排着的作废，记 `expired`：不会在解禁、连上以后一股脑发出去（18 第十节）。入队的时刻加期限不晚于此刻就算过了。时刻照本机的钟（「施工时定的」第 118 条）。回执的撤回从 NapCat 回了编号起算，不变。
6. **桥重启**：内存里排着的丢了；日志里入队了、没有结局的，当没发出去，不补发、不另记（施工单「要定的」第 3 条：可能已经发出去了、只是回执没记下，补发会说两遍）。群里这一回合入队过的，照日志重建投影时照样算进这一回合（「群里怎么叫她」第 1、2 条）；私聊的 `Spoken` 跟着丢，起来时从头订阅的私聊照日志补回（O-32，「怎么走」第 9 条）。
   **补发**（O-32，2026-10-11；施工单「要定的」三条照推荐定）：订阅补来的（「群里怎么叫她」第 1 条）、她说过但还没入队的话，说的时刻还在期限里（`at` 加 `queue_expire_seconds` 晚于此刻，和第 5 条一个算法、照本机的钟），补完了照先后照常过出站链（`sent` 是同一回合入队了的正文：照日志里同一个会话、同一个回合的 `queued` 比，同 O-25 中的去重）、拆段，拆出来的每一段同一回合入队过的不再发，留下的入队、发，运行日志一句记一行 `INFO reply resent venue=… chars=…`。过了期限的不补（同第 5 条：不合时宜，也不会在重启以后一股脑发出去）；这一轮调过 `skip_reply` 的不补（「提供者和不说话」第 3 条）；出站链丢了的不再记一行（当时照常过过链）。第一段入队过、后面的没有的（入了一半桥停了），后面的照发，不带引用、@（跟着第一段发过了）。入队以后照常排着、过期（期限从这一次入队算）。
7. **她被禁言**：NapCat 推来 `post_type = notice`、`notice_type = group_ban`（带 `self_id`、`group_id`、`user_id`、`sub_type`、`duration`，号的读法同「怎么走」第 5 条），`user_id` 等于 `self_id`（禁的是她）的才认；全员禁言（`user_id` 是 0）、禁别人的不认（施工单「要定的」第 2 条），记一行调试日志就丢（同第 5 条）。`sub_type = ban` 带 `duration`（秒）大于 0 的是禁言；`lift_ban`、`duration` 是 0 的是解禁；没带 `duration`、是负的、别的 `sub_type` 不认（「施工时定的」第 121 条）。
   - 禁言记 `events.append {session, kind: "ext.im.venues.muted", body: {until}}`：`until` 是收到通知时本机此刻加 `duration` 秒，写法同事件的 `at`（`miyu_kernel::time::Timestamp`，「施工时定的」第 122 条），算出来超出范围的不记（记一行 `WARN mute not noted`）；解禁记 `ext.im.venues.unmuted`，`body` 是 `{}`。会话照「群消息」第 3 条找，会话不在了同「怎么走」第 7 条再找一次；命令编号自己编（平台不重发通知，同「施工时定的」第 70 条）。成了记 `INFO mute noted venue=… seconds=…`、`INFO unmute noted venue=…`；被拒的 `WARN mute refused venue=… reason=…`。记下以后把这个会话留着的推送收进投影（「群里怎么叫她」第 2 条），再看一遍排着的（第 3 条）。
   - 她被禁言着（投影里 `until` 晚于此刻，第 2 条）：这个群的出站排着；进站链的 `Ctx.muted` 是真（「群里怎么叫她」第 5 条：谁说的都只记下，终端管理员 @ 也是）。解禁的通知来了、`until` 到了，照先后发；`until` 到了不另记 `unmuted`（`until` 是绝对的时刻，照日志算得出）。
   - 只照通知：NapCat 查禁言用的成员缓存会说错（18 第十三节），复查随 quirk 那一步（施工单「要定的」第 6 条）；错过了解禁的通知，最多等到禁言本来到期。
8. **定时**：跟核心的那一头等推送、等 NapCat 的消息的同时，睡到最早的过期时刻或者禁言到期的时刻（有东西排着的会话里最早的那一个；没有排着的不睡），醒了照第 3 条再看一遍：过期的记 `expired`，门开了的发出去。带停顿的那一段没到点的（第 10 条），到点的时刻也算进来。
10. **模拟真人一条分多条发送**（I-26，2026-10-22 项目主人定：内置功能，出厂开；I-49 起每张会话卡片单独设：卡片「发送消息处理」页的「模拟真人一条分多条发送」「打字速度」「去掉末尾句号」三格，写成规则的 `outbound.humanlike`、`outbound.typing_speed`、`outbound.strip_period`；原来设置页「通用」里管所有群和私聊的两个配置项 `im.humanlike`、`im.strip_period` 藏起来，照旧是卡片底下那一层，改过的值不丢）。这个会话前面还有没发完的（另一条线的分段还排着），新的一句第一段也照它想加打的工夫等（I-49，`Queue::busy`）：开着的，她的一句话过了出站链以后先照群聊内核的 `bubbles` 拆（`chat.md` 第五条第 9 条：照真人拆不拆、拆几条，在句号处都断、不够的挑逗号，每条之间停一会儿），拆出两段以上的照它，不然照旧按 `split_chars` 拆（`route/outbound.rs` 的 `pass`）。长文照「长文」先判，转图、合并转发的不拆。引用、@ 只在第一段（同第 1 条）。每段带离前一段停多久（第一段是零）：入队时记下最早什么时候交——前一段还排着的从它最早交的时刻算起，排空了的从入队的时刻算起，加这一段的停顿；门开着时没到点的那一段连同排在它后面的都等着，先后不乱；支线说的也排在主线的队里，所以先发完一个人的几条，再发另一个人的（`route/queue.rs`）。期限照旧从入队算（停顿最长 14 秒的 1.35 倍，远在 60 秒的期限以内）。桥重启补发（第 6 条）同一句拆得一样、停得一样（随机照这句话取种子）；发出去过一部分的，剩下的接着补、不再停。主动发消息（`chat_send`、`chat.send`，「主动发消息」）照旧按长度拆、一口气发：她调工具等着发完，照真人停会把这一步拖长几十秒。卡片「发送消息处理」页的「按顺序发送」关了的（施工 I-159，规则 `outbound.ordered`，2026-11-05 项目主人定）：入队就能交，不停顿、不等前一段 NapCat 回、不排在前面那段后面，也不挡后面的；门关着、过了期的照旧。
    - **一句的第一段**（I-58，2026-10-27 项目主人：并着回的几句还是秒发）：也照它打字的工夫（`typed`）停，从这个场所上一次交出去的时刻算（`queue.rs` 的 `last`）：刚发过的（这条线前面的几段、别的线并着回的）晚这么久发，早就发过的不用等，没发过的不等。原来（I-49）只在前面还排着时才等，前面刚交完、队空了的新一句就紧跟着冲出去（群里两句只隔一秒不到）。守着它的：`tests/humanlike.rs` 的 `replies_on_two_lines_go_out_one_after_another`。
9. **不在这一步的**：积压几条进 `miyu im status` 随状态页那一步；定时消息（带「不早于」入队）随定时的那一步。退信、贴表情是 O-25 下，见下面两段。

**展示**（O-46，2026-10-17 项目主人定：核心的 `show`（设计 35、`tools/show.md`）在场所会话里给人看的文件，图片发成图片，别的发成文件，发不了的告诉她；施工单「要拍板的」三条照推荐定：不走出站队列、发不了的记事实不另发一句、svg 当文件）：她调核心的 `show`，那次工具结果的效果里有 `file.shown`（`kernel/events-bodies.md`：`blob`、`name`、`media_type`……），桥照它发进 QQ（`core/route/shown.rs`）。不占编号的几段同「提供者和不说话」。

1. **哪里来的**：群会话（主线、支线）、私聊会话订阅着的事件里，`kind` 是 `tool.result`、`body.effects` 里 `kind` 是 `file.shown`、`blob`、`name`、`media_type` 三格是字的，一份一份发。补来的（订阅时从头补的，`backlog`）、这一轮不说话了的（`skip_reply`，照 `quiet` 这一刻知道的）不发。支线里的照主线发进群里。
2. **怎么发**：`media_type` 是 `image/png`、`image/jpeg`、`image/gif`、`image/webp` 的发成一个图片段（`send_group_msg`、`send_private_msg`，`file` 写 `base64://…`）；别的（PDF、文本、HTML、svg……）传成文件（`upload_group_file {group_id, file, name}`、`upload_private_file {user_id, file, name}`，`file` 写 `base64://…`，`name` 是 `file.shown` 的 `name`）。内容经核心的 `blob.get {blob, session, offset, length}` 一块块读（一块 512 KiB，`session` 是工具结果出现在的那条线：核心照会话的属主找）。一份各起一个任务（`chores`，同平台工具），跟核心的那一头不等，和她的话不排在一个队里，先后不保证。不过出站链、不进出站队列、不问出站挂接点（`chat.hook.outbound` 只管她的话）。
3. **记**：发成了一行 `INFO file shown venue=… kind=image|file`；没成的一行 `WARN file not shown venue=… kind=… why=…`。
4. **发不了**（她被禁言着 `muted`、那个号没连着 `unreachable`、读不出 `unreadable`、NapCat 回失败 `failed`、等不到 `unanswered`）：照 `facts/unshown.txt`（登记在 `docs/ledger.md`）写一块，经核心的 `session.note` 记进工具结果出现在的那条线（支线封存了的改记主线，同「退信」），`kind` 是 `unshown`、`why`、`detail`（NapCat 说的原话）、`name` 填进去；她下一步看得到：工具结果已经说了「给人看了」，这一块说其实没到。不改那次工具结果，不另发一句，要不要再说由她定。核心拒了的记一行 `WARN note refused`。

**守着它的**（`src/core/route/shown/tests.rs`、`shown.rs`）：只认工具结果里三格齐的 `file.shown`；常见四种图片发成图片段，svg、PDF、文本、HTML 传成文件。真核心（工具目录只装基础系统的 `show`，`tests/support/hooked.rs` 的 `showing`）拉起真桥、她照台词调 `show`：终端管理员私聊里一张图发成图片段、`base64://` 是图的原样，一份文本传成文件、带文件名，她的两句话照常发，运行日志两行 `file shown`；NapCat 回失败的，管理员名下的会话里记两块 `unshown`（`why="failed"`、文件名）。群里（O-46 补，核心钉到 f4eb1b1e，W-6 补以后 `blob.get` 带 `session` 读得到群会话的 blob）：终端管理员在群里 @ 她，图发成群里的图片段、文本传成群文件；她这一轮里被禁言了的不发，群会话里记两块 `unshown`（`why="muted"`），运行日志没有 `file shown`。

**传文件**（I-130，2026-11-04 项目主人定：往群里、私聊里传文件是平台的功能，不走核心的 `show`（给人看的，有 20 MiB 的上限，要读进来），照 QQ 自己的上限，im 不设）：工具 `qq_send_file {path}`（驱动的 `tools/send_file.rs`），私聊、群都给，`access` 是 `venue`，归清单的「聊天动作」。

1. **认哪些**：会话工作区（`tool.call` 的 `cwd`）里的普通文件，相对的照工作区算；照真实位置比，链接解开了再判，指出工作区的、不在的、是目录的答 `no-file {path}`（core1 11-04：场所会话关在工作区里，她碰不到的路径不能借它发出去）。
2. **谁读**：NapCat 读。只有从本机（回环地址）连进来的连接读得到这台机器上的文件（`Link::local_files`），别的答 `not-local`；号没连着答 `unreachable`。
3. **钉住**（core1 11-04 审出来的：判完到 NapCat 真去读之间有时间差，她能把文件换成指出去的链接，NapCat 不在沙盒里、以主人的身份读）：判过的文件硬链接进驱动状态目录（im 状态目录的 `qq/`）的 `outbox/`，名字 im 起（`<钉住的秒>-<进程号>-<第几份>`），交给 NapCat 的是这一份；链接好了再核一遍：原路径照样解在工作区里、和判的时候是同一个 inode，钉住的那一份也是，不然删掉、答 `no-file`。硬链接不了的（跨文件系统）、不是 Unix 的系统（核不了 inode）答 `unsendable`，不退回拷一份（拷也有同样的时间差）。传完、没传成都删；每次调用顺手清掉钉住超过 `upload_seconds` 加一分钟的（桥崩了没删掉的）。
4. **怎么传**：交给 im（`Effect::Upload`），当场答 `uploading {name, size}`；另起任务把钉住那一份的路径交 `upload_group_file`、`upload_private_file`（同「展示」第 2 条的传文件，只是 `file` 是路径不是 `base64://`），最多等 `upload_seconds`。没传成的照「展示」第 4 条记 `unshown`，QQ 收不了的就是 NapCat 回的原话。
5. **记**：同「展示」第 3 条（`kind=file`）。

**守着它的**（`tools/send_file/tests.rs`、`tests/send_file.rs`）：工作区里的照相对、绝对路径都认、钉进 `outbox/`；`..`、工作区外面的绝对路径、目录、不在的、指出去的链接不认（去掉工作区的检查，测试变红）；钉住以后原文件换成指出去的链接，钉住的那一份照旧是原来的内容（交原路径不钉，测试变红）；只清过了时限的。真核心拉起真桥、假 NapCat 从本机连进来（只在 Unix 上）：她在群里调两次，工作区里的那份把钉住的路径交 `upload_group_file`、答 `uploading`、传完删掉，工作区外面的答 `no-file`。

**退信**（O-25 下，2026-10-09；施工单「要定的」第 1、2 条照推荐定：一段一块、带那一段的开头；18 第十节「发不出去就退回给她，像退信」、Q15）：她的话没发出去（NapCat 拒了、等不到、连接断了、排过期了），她自己要知道，不然会以为群里看到了。经核心的 `session.note`（`venues.md`「记几块事实」）给那个会话记一块事实：这一轮还在跑的，她下一次请求看到；不在跑的，下一轮开头看到。接在 `route/sending.rs` 记 `failed` 的后面（「施工时定的」第 129 条）。不占编号。

1. **退哪些**：只退她的话（`queued` 的 `kind` 是 `reply`，群里的、私聊的都是）；提示、回执失败了不退：那是桥、核心写的，不是她说的。
2. **怎么退**：记了 `failed` 以后（「出站队列」第 4 条，四种 `why` 都算），`session.note {session, facts: [{kind: "undelivered", text}]}`，命令编号 `<入队那一条的序号>/note`。支线说的（`queued` 的 `line` 是支线，O-36）记在那条支线，回 `session_sealed`（已经封存了）的改记在主线（施工单「要拍板的」第 6 条：支线一般说完就封存，只记支线这句谁都看不到）。一段一块（施工单「要定的」第 1 条）：一段只有一个结局，只退一次；同一个命令编号再发核心只算一次。她一句话拆成的几段（I-26，「出站队列」第 10 条）接连没成的只退一块：每段照旧记 `failed`，头一段退信，同一句（同一条线、同一个回合）后面带停顿的几段接着没成的不再退；这个会话中间发成了一段的，再没成的照旧退（`route/sending/bounce.rs`，退过的那一句记在 `Route` 的 `bounced`）。
3. **写什么**：`text` 照`im/data/facts/undelivered.txt` 填（给模型看的字，登记在 `docs/ledger.md`；桥起来时和出厂数据一起读、查过字段，「场所规则和出厂数据」第 2 条）：`why` 是 `failed` 的 `why`；`detail` 是 `failed` 的 `detail`（NapCat 说的原因），没有的填空的；`text` 是她那一段去掉首尾空白以后的头 30 个字符，认得出是哪一句（施工单「要定的」第 2 条，「施工时定的」第 130 条）。字段照内核的模板转义（`Template::render`：没有引号、尖括号）。出厂的样子（排过了期的一段）：

   ```
   <undelivered why="expired" detail="">Your message starting "大家说得都有道理。那就这么定了：周六上午十点在东门集合，别迟" was not sent; the chat never saw it.</undelivered>
   ```

4. **记**：成了记一行 `INFO undelivered noted venue=… why=…`；被拒的（照说不会）记一行 `WARN note refused venue=… reason=…`，不再试；核心断开了照「怎么走」第 11 条桥停下。正文不进运行日志。
5. **不重发**：她看到了自己决定要不要再说（施工单「不做什么」）；她再说一遍是想要的。

**贴表情**（O-25 下，2026-10-09；施工单「要定的」第 3 到 5 条照推荐定：桥重启时贴着的不摘、贴在她要回的那一条、判下来要回才贴；18 第七节那张表的「贴表情」一列，旧版的效果）：群里冲她来、续聊她的那一条，判过要回的，先在那条消息上贴一个表情，让人知道她看到了、在回；她回了、这一轮完了、或者过了一阵还没回，摘掉。在 `route/reaction.rs`（「施工时定的」第 131 条）。不占编号。

1. **什么时候贴**：群消息判下来要回（「群里怎么叫她」第 7 条，结局是回），`session.respond` 成了（开了一轮或者并进一轮；回 `already_answered`、`not_ambient` 的不贴，「施工时定的」第 133 条），主触发是冲她来（`direct`）、续聊（`continuation`）的才贴：主触发照算数的条件取（`Conditions::primary`，`chat.md` 第三条第 7 条），顶替的照合起来的条件取，随前一条（`chat.md` 第四条）。抽样、刚说过话、违规旗的不贴；判官在判的时候不贴（施工单「要定的」第 5 条：判官可能说不回，贴了又摘，看着像她犹豫）；私聊不贴。
   - 贴在她要回的那一条上：判的几条里最后一条，和引用同一条（施工单「要定的」第 4 条，「施工时定的」第 106 条）。
   - 顶替接过去的（`supersede.inherit`）：前一条贴着的当场摘掉，贴到这一条上（旧版同样，「施工时定的」第 134 条）。
2. **怎么贴**：`set_msg_emoji_like {message_id, emoji_id, set: true}`：`message_id` 是那一条的平台编号（`venue.msg`）原样写成字，`emoji_id` 是 `bridge.json` 的 `reaction_emoji`（出厂 `"289"`）；经收进这个群的那个机器人号那时的连接（「施工时定的」第 132 条）。贴、摘是另起的任务，跟核心的那一头不等它。
3. **什么时候摘**（`set: false`，别的同上）：收了那一条的那条线的那一轮（主线、支线推来的 `turn.started`、`turn.joined` 的 `triggers` 有它的那一轮，支线的照对照表换回主线序号，O-36）发出去第一段（推来的 `venue.delivered` 的 `(line, turn)` 是它）、那一轮结束（`turn.ended`）、贴了以后过了 `bridge.json` 的 `reaction_seconds`（出厂 600），先到哪个算哪个，只摘一次。贴不上的不摘。并进一轮、那一轮没再请求就结束、核心接着开一轮的，照前一轮结束摘（和判过要回的那一笔一样，「施工时定的」第 91 条）。
4. **记**：不入出站队列、不记事件。贴、摘成了各记一行 `INFO reaction set|removed venue=… message=…`；没成的记一行 `WARN reaction not set|not removed venue=… message=… error=…`（调用的错；那时没连着的照断了记，`Closed`），不再试。桥停下、重启时贴着的不摘（施工单「要定的」第 3 条：不记事件就不知道贴了哪些；贴着一个表情的代价小，重启少见）。

**提供者和「不说话」**（O-26，2026-10-09；施工单「要定的」五条照推荐定：照她的回复里的调用块认、`reason` 必填、理由不另记事件、`access` 是 `read`、登记被拒了记 `ERROR` 桥照跑；18 第七节 Q5、第十一节）：群里的回合都是判过才开的，判官、加值项也会看错（这句其实是对别人说的、她插一句没意思）。每个场所会话都有一件 `skip_reply`：她用了，这一轮什么都不发。桥第一次当提供者（`providers.md`）：起来时经 `provide` 登记自己的工具，答核心反向发来的 `tool.call`；撤回、禁言、发消息这些平台工具以后照同一条路加。说明和答的话随出厂数据读（`rules/tools.rs`），登记、答请求在 `core/provider.rs`，认「这一轮不说话了」在 `route/quiet.rs`（「施工时定的」第 138 条）。不占编号。

1. **登记**：握手以后、开监听以前，经并着发的调用口发 `provide {tools}`（I-70 中上：挂几个驱动的，每个驱动的那一套照驱动的先后合成一份；名字照平台前缀分开，`qq_*`、`tg_*`，核心 IM-3 照前缀认平台；两套里有同名的是驱动写错了，桥起不来，问题里说是哪一件；哪个驱动的配置变了照每个驱动这一刻的配置重算，变了才重新登记；调用照这件工具是哪一套的取平台、配置、状态目录，场所是别的平台的不叫驱动做，答那一套的 `unreachable`、运行日志 `WARN platform tool failed why=another_platform`）：桥答得了的每件（O-26 只有 `skip_reply`；O-31 加 `recall`、`mute`、`poke`，见「平台工具（一）」）一个 `{name, description, input_schema, access, venues}`，`description`、`input_schema` 照`im/data/tools/<名字>.json`（`{description, parameters}`，`miyu_tool::load::spec` 读；起来时和出厂数据一起读，「场所规则和出厂数据」第 2 条）；`skip_reply` 的 `access` 是 `read`（施工单「要定的」第 4 条：不碰主机、不往外发），`venues` 是 `["private", "group"]`，不写 `timeout_ms`。哪几件、各自的 `access`、`venues` 跟着答它的代码写，不照目录列（第 138 条）。写出去就接着起来，不等回应（第 139 条）：核心一个连接的请求照先后一条条办，之后的 `venue.session` 造的会话就有它；回应另起一个任务等。成了记一行 `INFO tools provided count=…`；被拒的（`bad_tool`、`not_a_provider` 这些）记一行 `ERROR tools not provided reason=… detail=…`（`detail` 是拒绝的 `data` 原样），桥照旧收发消息：工具没了，话照说（施工单「要定的」第 5 条）。桥每次起来、连上核心都登记一次；核心重启以后、桥登记以前，核心照登记缓存先有它（`providers.md`「登记缓存」）。
2. **答请求**：跟核心的那条连接上读到带 `id`、带 `method` 的一行，是核心发来的请求：读的一头当场答（另起一个小任务写回应），不交给跟核心的那一头（第 140 条）。
   - `tool.call` 照 `params.tool` 答：`{"jsonrpc": "2.0", "id": <原样>, "result": {"blocks": [{"type": "text", "text": …}], "error": 布尔, "end_turn": 布尔}}`，`end_turn` 只有 `skip_reply` 带、是真（O-38，第 3 条），别的不写。不认识的工具回 `error: true` 和`im/data/tool-results/unknown.txt` 那一句（字段 `name` 是工具名，和核心的 `core/tool-results/unknown.txt` 同一个说法，第 141 条），记一行 `WARN unknown tool called tool=…`。
   - 结果带给人看的那一句 `human`（施工 I-344，核心 PK-H1）：`{"key": "software/im/<名字>", "fields"?}`，模板在包文件夹顶上的 `human/<语言>.json` 的 `said`（核心只读包文件夹顶上的 `human/`，不读 `data/`），核心照英文那一份查占位。答模型的那一句到给人看的那一句照 `toolset/human.rs` 的表，英文拼出来的字段（花费、平台的原话、`1h 30m` 这种时长、联系人的类别）不带；发到哪个会话、转交给谁、禁言多久（照能整除的单位）、传几个文件由办的那一处补。拼在结果前后的「哪个场所」「更早还有」不出这一句。发消息的三件 `subject` 写 `["text", "request", "files"]`，标题后面跟第一个有值的。
   - 别的方法回 JSON-RPC 的「没有这个方法」：`{"code": -32601, "message": "unknown_method", "data": {"reason": "unknown_method"}}`，记一行 `WARN core request not understood method=…`。
   - `tool.cancel`（通知，不带 `id`）记一行调试日志 `tool cancel`（`session`、`call_id`）：这一步的工具都当场答完，没有可停的。
3. **`skip_reply {reason}`**：`reason` 必填（施工单「要定的」第 2 条：18 第七节「理由只记进日志」，回放、看判官判得对不对要它），参数不写说明（第 143 条）。
   - **认**：会话推来的她的一条回复（`message.assistant`）里有工具调用块（`type` 是 `tool_call`）、`name` 是 `skip_reply` 的（I-70 中上：「不说话」的工具名是一组，每个驱动报的那一件都认），这一回合（同一个会话、同一个回合编号）就算不说话了：这一条里的字和这一轮以后她说的字都不过出站链、不入队、不发，一条记一行 `INFO reply dropped venue=… why=skipped chars=…`（同出站链丢了的那一行，不记原文）；推来这一轮的 `turn.ended` 清掉（第 142 条），核心接着开的下一轮回合编号是新的，照常发（O-38）。调用没成的（桥停着、出错：`end_turn` 核心不认）核心照旧接着请求，这一轮以后说的照旧不发（第 240 条）。照回复里的调用块认、不等 `tool.call`（施工单「要定的」第 1 条）：同一条回复里先说的字，桥收到时工具还没执行，等调用来了字已经发了。群里照订阅推来的认，从头补来的也认（桥重启时还在跑的那一轮照样认得出）；私聊照订阅以后推来的（「怎么走」第 9 条）。
   - 这一轮在调用以前已经入队的照旧发：收不回。
   - **答**：`tool.call` 回`im/data/tool-results/skipped.txt` 那一句（英文、短：这一条回复里写的都没发；O-38 以前是「这一轮写的都不会发出去」，第 239 条），`error` 是假、`end_turn` 是真（O-38，`providers.md` 的 `tool.call`）：核心这一步齐了不再请求模型，这一轮照 `completed` 结束、`by` 是这一次调用；同一步别的工具照常跑完；这一轮里并进来、排着的（又 @ 她的），核心接着开下一轮，照常发（第 238 条）。理由不另记事件（施工单「要定的」第 3 条：调用块、参数本来就记在会话日志的 `message.assistant` 里）。
   - 群里、私聊都有，本机的会话没有（`venues` 不含 `local`）。场所会话的工具面照它用的预设挑（`providers.md`「造会话时的工具面」）：`skip_reply` 归清单的功能 `im-chat`（「聊天动作」，I-91 起；原来是唯一的功能「QQ 工具」），预设关了这个功能的没有它（施工 F-3，`presets.md`）。出厂的场所规则不写预设，照 `preset.default`，出厂是「全部功能」，开着；「基础功能」不开它。
4. **给人看的**：显示名在包文件夹 `data/human/{zh,en,ja}.json` 的 `tools`：`skip_reply` 是「不说话」「Skip reply」「返事しない」（`ja.json` O-45 起是日文，同「给人看的字」）。施工 S-6 上字挪进包文件夹以后核心不再读它们：桥 `provide` 时每件带 `display_name`（`{语言: 名字}`，照每种语言那一份的 `tools.<名字>.name`，有几种语言的文件带几种，空白的不带；读得到却读不懂的那一份是打包的错，`rules/names.rs`），同第三方包（作者说明第四节第 4 条），核心照它进 `human.get`，头和核心的视图照它写这一次调用的标题。名字后面跟哪一个参数（`skip_reply` 的 `reason`、`mute` 的 `seconds`、`fetch_media` 的 `msg`）照同一处的 `subject`，`provide` 时带 `subject`，核心一起放进 `human.get`（`providers.md`）。

**平台工具（一）：撤回、禁言、戳一戳**（O-31，2026-10-10；工具和规矩是 18 第十一节定的：撤回的目标以回复的那条为准、不信模型给的编号，禁言单位是秒、结果写明换算成多久、默认不动群主和群管理员；施工单「要定的」四条照推荐定：目标从叫她做的那条的引用、@ 取，秒数 0 到 2592000、0 是解禁，不能做的回一句 `error: true`，名字 `recall`、`mute`、`poke`）：收发消息以外，群里常用的三件事。照「提供者和不说话」那条路登记、答。对谁做是纯逻辑（`route/platform.rs`），收投影、核对编号、调 NapCat、答核心在 `route/acting.rs`（「施工时定的」第 176 条）。O-48（2026-10-17 项目主人定：工具只做动作，做不做由她判断，程序不替她判断）起不挡人：谁叫的都做、禁谁都交给 QQ，撤回能给编号、禁言能给号。不占编号。

1. **登记**：同「提供者和不说话」第 1 条，三件跟 `skip_reply` 一起 `provide`，说明照`im/data/tools/<名字>.json`：

   | 工具 | 参数 | `venues` | `access` | 调的动作 |
   |---|---|---|---|---|
   | `recall` | `msg`（字，可不写：她看得到的 `msg=` 编号，O-48） | `private`、`group` | `venue` | `delete_msg {message_id}`：编号照她给的、引用里的原样（字） |
   | `mute` | `seconds`（整数，必填；说明写 0 是解禁、最多 2592000），`user`（整数，可不写：QQ 号，O-48） | `group` | `venue` | `set_group_ban {group_id, user_id, duration}` |
   | `poke` | `user`（可选，施工 I-32） | `private`、`group` | `venue` | 群里 `group_poke {group_id, user_id}`，私聊 `friend_poke {user_id}` |

   号写成整数：NapCat 照它的参数格式转成字（`SetGroupBan.ts`、`SendPoke.ts` 的 `Value.Parse`；`DeleteMsg.ts` 数和字都收）。`access` 都是 `venue`（在场所里做的事，第 177 条，`providers.md`「在场所里做的事」）：权限策略在场所会话里放行、不问人，本机的会话里拒绝（`not_in_venue`，兜底：本机的会话的工具面本来没有它们）。O-48 起谁能叫、能动谁桥不挡，QQ 不让的照 NapCat 的原话回。本机的会话没有（跨场所随后面一步）；预设关了「聊天动作」（禁言、踢人是「群管理」）的会话没有（同 `skip_reply`）。
2. **交给跟核心的那一头答**：读的一头读到 `tool.call`、工具是这三件的，不当场答（`skip_reply`、不认识的照旧当场答，第 140 条），照推送交给跟核心的那一头：要这个会话的投影、群成员的缓存、机器人号的连接，都在那一头手上。`session` 是支线的（O-36），照它找到主线：投影、发到哪、群成员的缓存都照主线的。那一头照先后办到它：先把这个会话留着的推送收进投影（同「群里怎么叫她」第 3 条；私聊同「怎么走」第 9 条那条路），照第 3、4 条定对谁做；认不出目标的当场答，做的另起一个任务（`chores`，同贴表情）核对她给的撤回编号、调 NapCat、答核心，那一头接着办别的（第 178 条）。回应照原样的 `id`，写法同「提供者和不说话」第 2 条。这个会话桥不认识的（桥重启以后这个场所还没来过消息）答 `unreachable`。
3. **叫她做的那条**：这一轮她在回应的那一条。群里是投影里调用所在那条线（主线或者支线，O-36）这一轮她回的那一条（`turn.started` 的 `triggers` 的最后一条，并进来的换成 `turn.joined` 的最后一条，「群里怎么叫她」第 2 条，和核心记 `tool.call` 的 `by` 一个取法）；它的发的人和叫的人对不上的（照说不会）、那条线不在跑的，当没有这一条。私聊是这个会话推来的最近一条人说的话（第 179 条）。
   - **叫的人**：`tool.call` 的 `by` 是外部身份的照 `by.id`；私聊里核心照对应表认出的终端管理员记成本人（`kind` 是 `person`），照它经的平台身份 `by.via`；别的（没有触发、本机的人）没有。
   - 投影另记每条人说的话的引用（`venue.reply_to`）和 @ 了谁（`venue.mentions`，不含她），「群里怎么叫她」第 2 条；私聊只记最近一条的引用。
   - O-31 到 O-47 这里还认「管理的人」（`owner`、`by.role` 是 `manager`、`venue.binding` 认出的终端管理员）挡撤别人的、禁言，O-48 去掉。`venue.binding` 留给命令被拒的那一句认终端管理员（「斜杠命令」第 4 条）。
4. **对谁做**（`route/platform.rs`，纯逻辑；O-48 起不挡人）：
   - `recall`：她给了 `msg`（整数，或者写成十进制整数的字，同 `fetch_media`）的撤它，撤以前 `get_msg` 核对在不在这个会话里（群里是这个群的，她的、别人的都算；私聊里是私聊的，发的人是对方或者她）：写错的、NapCat 找不到的、不在这个会话里的回 `not-found`（编号是数字，人打得出别的群的；这是认目标，不是替她判断）。没给的撤那条引用的那一条（`reply_to`），不核对；没有那一条、没引用的回 `no-quote`。撤不撤得了由 QQ 说：她在群里不是群主、管理员的撤不了别人的，私聊只能撤她自己的、两分钟以内的，不让的照 NapCat 的原话回（`failed`，第 180 条）。
   - `recall` 一次几条（施工 I-299，2026-12-05 项目主人私聊叫她撤群里一段话题，约 200 条要调 200 次）：`msgs` 是编号的列表、最多 32 条（同禁言、踢人的 `users`，重的去掉），和 `msg` 二选一；说明里只写 `msgs`，`msg` 照旧认。一条条先核对再撤，一条的照原来那一句答，几条的头一行 `batch {done, total}`、一条一行 `msg=…: ` 接那一句；连接断了的后面的不再试。列表写错的回 `bad-args`，`msg` 写错的照旧 `not-found`。私聊里写 `group` 的去那个群撤（`ToolSet::aims`：撤回不进终端的工具面，私聊、群里照设计 13 的认法指到别的场所）：终端管理员、白名单成员私聊里直接叫的照办，群里只有终端管理员直接叫的照办，别人叫的回 `only-here`。
   - `mute`：`seconds` 不是 0 到 2592000（30 天，QQ 的上限）的整数回 `bad-seconds`。她给了 `user`（正整数，或者写成正整数的字）的禁他，写错的回 `no-target`；没给的：目标是那条引用的那一条的发的人（投影里认得出的；是她自己的不算）和那条 @ 的人（不算她），合起来去重：没有的回 `no-target`，不止一个的回 `many-targets`。谁叫都禁。O-48 去掉了原来先问身份的 `protected`（第 181 条的挡法），指望动不了的照 NapCat 的原话回；I-97（项目主人 11-02）起禁言、解禁、踢人动手之前都先现问对方（`tools/moderate/target.rs`，同踢人原来那一处）：不在群里的回 `not-members`；群主谁都动不了、管理员只有她是群主时动得了，回 `protected`，不调 NapCat。原因：QQ 照 OneBot 收得下禁言管理员的请求、回成功，实际没禁上，原话等不来。
   - `poke`：给了 `user` 的（施工 I-32，2026-10-23 项目主人定：以后的 loop 里没有她在回的那一条，她要能戳群里任何人）：群里先核对是不是群成员（缓存着名字的算是，没有的现问 `get_group_member_info`，不是的回 `not-members {who}`、不戳），私聊里只能是对方、别的回 `no-target`，号写错的回 `bad-args`。没给的：私聊戳对方。群里：那条 @ 的人（不算她），一个的戳他，不止一个的回 `many-targets`，没有的戳叫她的人（`by.id`）；都没有的回 `no-target`。谁叫都行。戳成了默认结束这一轮（施工 I-278，2026-12-01 项目主人定：同表情包的 `meme_send`，默认只戳不说话，不再补一句「戳回去了」）：结果带 `end_turn`，核心这一步齐了不再请求，同一条回复里写的字照常发；`end` 写假的不带、接着说。没戳成的不带。
5. **答**（`im/data/tool-results/`，给模型看的字，登记在 `docs/ledger.md`；桥起来时和出厂数据一起读、试换过字段，「场所规则和出厂数据」第 2 条）：成了的 `error` 是假：`recalled`、`muted {who, duration}`、`unmuted {who}`、`poked {who}`。`duration` 照人的单位写：天、时、分、秒各一段，`30d`、`1h 30m`、`45s`，0 的一段不写（第 182 条）；`who` 是群成员缓存里的名字（洗法同「群消息」第 6 条的 `name`），没有的、私聊里的写号。不做的、没成的 `error` 是真：

   | 句 | 什么时候 |
   |---|---|
   | `no-quote` | 撤回：没给 `msg`，叫她做的那条又没引用（或者没有那一条） |
   | `not-found` | 撤回：`msg` 写错了、NapCat 找不到、不在这个会话里（O-48，和 `fetch_media` 共用一句） |
   | `no-target` | 禁言：`user` 写错了，没给的引用、@ 都认不出人；戳一戳：没 @，也不知道谁叫的 |
   | `many-targets` | 禁言、戳一戳：不止一个人 |
   | `bad-seconds` | 禁言：秒数没写、不是整数、出了范围 |
   | `failed {detail}` | NapCat 回了失败：`detail` 是它的 `message` 去掉首尾空白、截到 200 个字符（同「出站队列」第 4 条的 `rejected`），空的换 `wording`，再空的写 `retcode` |
   | `unreachable` | 那个机器人号没连着、连接断了；桥不认识这个会话（第 2 条） |
   | `unanswered` | 等了 `call_timeout_seconds` 没回：可能做了 |

   私聊里调到 `mute`（照说不会：`venues` 不给）的照不认识的工具回（`unknown.txt`）。
6. **记**：不另记事件：调用、参数、结果都在会话日志里；撤回以后 NapCat 推来 `group_recall`、`friend_recall`，照「撤回」记 `venue.recalled`。运行日志：成了一行 `INFO platform tool done venue=… tool=…`；不做的 `INFO platform tool refused venue=… tool=… why=…`（`why` 是那一句的名字）；NapCat 没成的 `WARN platform tool failed venue=… tool=… why=…`（`failed`、`unreachable`、`unanswered`；桥不认识的会话写 `session=…`，没有场所）。
7. **群成员的缓存多记身份**（「群消息」第 5 条）：群消息的 `sender.role`、`get_group_member_info` 回的 `data.role`（`owner`、`admin`、`member`；别的、没有的不记）按群、按号记，记多久同名字（`member_names_seconds`）。O-48 起禁言不再问身份，记下的身份留给以后查群成员。
8. **给人看的**：显示名在 `human/{zh,en,ja}.json` 的 `tools`：`recall`「撤回」「Recall」，`mute`「禁言」「Mute」（`subject` 是 `seconds`），`poke`「戳一戳」「Poke」（日文 O-45 起照 `ja.json`：「取り消し」「発言禁止」「つつく」）。

**平台工具（二）：取图、视频、文件**（O-33，2026-10-11；项目主人定的四条：近况那一行写清种类、名字、大小，一条里几样的标第几个；冲她来的那条和它引用的那条里的图当场取、带上原图，旁听的不带；她调 `fetch_media` 才去取，图交回看、视频文件存进工作区；语音先不转文字、写一句占位。施工单「要定的」四条照推荐定：工具名 `fetch_media`，图作为工具结果的图片块交回，视频、文件放会话工作区的 `qq-files/<编号>-<第几个>-<名字>`，一条最多 4 张。施工中 2026-10-11 主会话定：第几个不分种类数、私聊这一步不给 `fetch_media`、先下 url 再读本机路径再解 base64、桥依赖 `miyu-http` 和 `base64`。O-35，2026-10-11：私聊也给，取之前核对那一条在这个会话里）：群里带的东西她原来只看到 `[image]` 这样的记号。近况那一行的写法是核心的（`kernel/request.md`「群里的一行」）；桥填大小、当场取图、答 `fetch_media`。照「提供者和不说话」那条路登记、答。不占编号。

1. **登记**：同「平台工具（一）」第 1 条，说明照`im/data/tools/fetch_media.json`：

   | 工具 | 参数 | `venues` | `access` | 调的动作 |
   |---|---|---|---|---|
   | `fetch_media` | `msg`（字，必填：近况那一行的 `msg=`；整数也认），`index`（整数，可以不写：那一条里第几样，从 1 数，就是那一行的 `#n`，合并转发里的接着数（I-75）；不写是 1） | `private`、`group` | `venue` | `get_msg {message_id}`，再 `get_image {file}`（图）或 `get_file {file}`（视频、文件） |

   O-33 只给群（私聊里人说的话照原样渲染，她看不到消息编号）；O-35 起私聊也给：O-35 起造的私聊会话，带了东西的那条正文后面写 `[msg=…]` 和记号（`kernel/request.md`「群里的一行」私聊那一条）。O-35 以前造的私聊会话看不到编号，工具面里照样有它（工具面照目录换，`providers.md`），她点不了名，用不上。说明写 `from a QQ message`，`not-found` 那一句写 `in this chat`：群里、私聊里都说得对（O-35 从 `group message`、`in this group` 换过来，量过重量不变，登记簿那两格）。`access` 是 `venue`：去平台取东西、写进这个会话自己的工作区，是在场所里做的事（同「平台工具（一）」第 1 条）。预设关了「查询信息」的会话没有。 I-264 起说明写成「from a message or a forward in it」、`index` 写成「The #n shown. Default 1.」（2026-11-20 项目主人定）：主人本机的群会话从不去取合并转发里的图，推理里一律当「转发里的图看不到」，说明补上转发里的也算、`#n` 就是记录里标的那个。
2. **认段、取法**（照 NapCat 主线源码核过：`GetFile.ts`、`GetImage.ts`、`GetMsg.ts`、`api/msg.ts`，「施工时定的」第 195 条）：「群消息」第 2 条认段时记下大小（`file_size`）和怎么取：`image` 段（图、表情包、NapCat 发成图的商城表情）照图取，`video`、`file` 照文件取，`record`、`face`、`mface` 取不了。`get_image`、`get_file` 的 `file` 是段里的编号（图的 `file`、视频的 `file`、文件的 `file_id`）：NapCat 先把东西下到它那台机器上再回，回应里 `url`（图、视频是下载地址；文件是它那台机器上的路径）、`file`（它那台机器上的路径）、`file_name`，开了 `enableLocalFile2Url` 的另有 `base64`。群文件也照 `get_file` 取（`get_group_file_url` 只回地址、要 packet 后端，不用）。
3. **冲她来的那条给原图**（`route/pictures.rs`）：群里冲她来的（「群里怎么叫她」第 4 条：@ 她、引用她（照这个群的投影）、关键词开头）、私聊收下的（「怎么走」第 7 条：找得到会话的才取，陌生人的不取），交 `session.send` 以前，引用的那一条（`get_msg` 现认段）和这一条里照图取的那几样，带的图都取（I-254 起不限张数，原来各取头 `message_images` 4 张；照段的先后），经收进它的机器人号的连接 `get_image`（等 `call_timeout_seconds`），照第 5 条拿到字节（下载也等这么久），经 `blob.open`、`blob.write`、`blob.close` 存成 blob（名字 `msg-<编号>-<第几个>`，第几个照那一条带的东西从 1 数），`attachments` 带上，引用的那一条的在前。私聊里这一条自己的图交上了的，`venue.media` 里那一样记 `shown: true`（O-35：O-35 起造的私聊会话写记号时跳过它，编号照旧连着数）；引用的那一条的不在 `media` 里，不记；群里冲她来的那条不记（一行里照旧写着记号）：2026-10-11 拿开发端点实测过，记号和原图同时在，`kimi-k3`、`gemini-3.8-flash` 各 60 次没有一次再 `fetch_media` 取那一张，和不写记号的一样，记号还把图和那一条连起来，不值得为它再动群会话的快照（主会话定）。几张一起取，等最慢的那一张。取不到的、存不成图的不带，记一行 `WARN picture not fetched venue=… message=… index=… why=…`（`why` 是 `failed`、`unanswered`、`unreachable`、`unfetched`、`not_an_image` 或核心的原因码），消息照送。群消息都先记下再判开不开一轮（「群消息」第 6 条），交的时候还不知道，照「冲她来」取（2026-10-11 主会话定）：判下来只记下的，图在 blob 里，近况那一行只写字，她看不到；旁听的不取。私聊只有图、取到了的照送（`text` 是空的），一张都没取到、又没有字的照旧不送（「施工时定的」第 67 条）。核心照会话的属主把 blob 拷过去（`venues.md`「`venue.session`」第 3 条）。
4. **`fetch_media`**（`route/fetching.rs`）：读的一头照推送交给跟核心的那一头（同「平台工具（一）」第 2 条）。先收这个会话留着的推送；桥不认识这个会话的答 `unreachable`。一轮取几次不限（I-254，2026-11-19 项目主人定；原来 `fetch_per_turn` 4 次，满了答 `too-many`）。`msg` 不是整数（字也认，最多 20 位，可以有负号）的答 `not-found`。别的另起任务（`chores`），跟核心的那一头不等 QQ：
   1. `get_msg {message_id: msg}`（等 `call_timeout_seconds`）：回失败的（没有这一条、过期了）、那一条不在这个会话里的答 `not-found`，不取、不写（核对归属：编号是她给的，人也打得出假的 `[msg=…]` 骗她去取别处的消息）：群里回的 `group_id` 要是这个群；私聊里 `message_type` 要是 `private`、`user_id` 要是这个人（O-35，核心 2026-10-11 审形状时要的：这个人在群里说的、别人的私聊、她自己发的都不认）；没连着、等不到的同「平台工具（一）」答 `unreachable`、`unanswered`。
   2. 照「群消息」第 2 条现认段（桥重启了也认得），和交给核心的 `venue.media` 一样洗过（第 6 条），取第 `index` 样：超过这条自己带的几样的，照「群消息」第 2 条 `forwards` 的数法往合并转发里找（I-75：内联的照它，没内联的调 `get_forward_msg`）；没有的（`index` 写错的当 0）答 `no-item {count}`（那一条连转发里编到的有几样）；取不了的（语音、小黄脸、`mface`）答 `not-fetchable`。
   3. 照第 2 条取（`get_image`、`get_file` 等 `fetch_seconds`，出厂 120 秒：大的视频 NapCat 要先下完），照第 5 条拿到字节。合并转发里的（I-75）先照段里的 `url`（`http`、`https` 的）下：`get_image` 照编号找的是外面那一条消息，转发里的不一定认（旧 Miyu 看转发里的图也是照地址下）；转发是取的时候现读的，地址不过期；下不下来的再照编号取。NapCat 回失败的答 `failed {detail}`（它说的，同「平台工具（一）」）；回了但哪儿都拿不到的答 `unfetched {detail}`（每一样为什么，截到 200 个字符）。
   4. 图：存成 blob（名字同第 3 条），答一块图片块 `{type: "image", blob, name, media_type, width, height}`（照 `blob.close` 的回应），`error` 是假。核心照调用它的会话属主拷 blob（核心 O-2 三补，`providers.md`）。存不成图的（太大、不是图）照文件存。
   5. 视频、文件（和存不成图的图）：照第 5 条写进工作区，答 `saved {path}`（相对工作区的路径，用 `/` 隔开，例如 `qq-files/602-1-排班.pdf`；她 `read` 照工作区解析相对路径），她再 `read`；视频她自己用 `shell` 调 ffmpeg 抽帧进工作区再 `read`，不另做工具（群会话的 `shell` 在沙盒里，读只准系统目录和工作区，核心 5-12 上下；macOS、Windows 等核心 5-12 再补，现在一律拒）。2026-10-11 拿开发端点（`kimi-k3`）真跑过：她没靠提示照 `fetch_media`、`ffprobe`、抽帧、`read` 几张帧的顺序做，答对了视频内容。写不了的答 `not-saved {detail}`。文件名的名字那一段照段的 `name`，没有的照 NapCat 回的 `file_name`，再没有的照编号。
   6. 图最多 `image_max_mb`（`bridge.json`，出厂 20 MB；施工 I-23，2026-10-22 项目主人定，漏洞排查报的：冲她来的那条会自动取图，陌生人 @ 她就能叫桥去下）：冲她来的那条自动取的、`fetch_media` 取的、头像都照它；段里写了大小（`file_size`）、超了的不下（自动取的记 `WARN picture not fetched why=unfetched`，她要的答 `unfetched`，`detail` 是 `over 20 MB`），没写的下载读到上限就停、本机路径先看大小、base64 照长度估。视频、文件照旧不设上限（2026-10-11 项目主人定）：整个读进内存再写（「施工时定的」第 199 条）。
5. **拿到字节、写进工作区**（`media.rs`）：
   - 照先后试：回应里 `http`、`https` 的地址（`miyu-http` 的 GET 客户端：连接 10 秒，整个照这一次等多久；回环地址不走代理，别的照环境变量；地址只认这两种协议，2026-10-11 主会话定：很多人的 NapCat 跑在 Docker 里，本机路径读不到）；`file`、`url` 里的本机绝对路径（`file://` 开头的去掉这一段；要是普通文件）；`base64`（`base64://` 开头的去掉这一段）。都不行的交回每一样为什么。
   - 工作区是 `tool.call` 的 `cwd`（这一轮的工作目录，`providers.md`「`tool.call`」）：`~`、`~/…` 换成系统的家目录；换完不是绝对路径的（`~别人`、相对的）不写。只写进它下面的 `qq-files/`：没有的建上；是链接、不是目录的不写；`qq-files` 的真实位置要还在工作区的真实位置里。
   - 文件名 `<编号>-<第几个>-<名字>`：名字去掉 `/`、`\`、`:*?"<>|`、控制字符，去掉开头的点和空白、结尾的点和空白，留 80 个字符；洗完是空的写 `<编号>-<第几个>`。编号只会是整数（第 4 条）。
   - 先在 `qq-files/` 里写一个临时文件（`.<16 位随机十六进制>.part`，新建、不跟链接），写完、落盘、改名成那个名字：同一个文件取两次照新的换掉，读的一方看不到写了一半的；名字那里原来是链接的，换掉的是链接本身，不写进它指的地方。写不成的删掉临时文件。
   - `qq-files/` 里的东西这一步不清（她要的才下，不多）：以后再看（「施工时定的」第 201 条）。
6. **答**（`im/data/tool-results/`，给模型看的字，登记在 `docs/ledger.md`）：成了的 `saved {path}`（`error` 是假）和图片块；不做的、没成的 `error` 是真：

   | 句 | 什么时候 |
   |---|---|
   | `not-found` | `msg` 不是整数；QQ 说没有这一条；那一条不在这个会话里（群里不是这个群的，私聊里不是这个人在私聊里发的） |
   | `no-item {count}` | 那一条没有第 `index` 样 |
   | `not-fetchable` | 那一样是语音、小黄脸、`mface` 商城表情 |
   | `failed {detail}` | NapCat 回了失败（同「平台工具（一）」） |
   | `unfetched {detail}` | NapCat 回了，东西拿不到手 |
   | `not-saved {detail}` | 写不进工作区 |
   | `unreachable`、`unanswered` | 同「平台工具（一）」 |

7. **记**：不另记事件：调用、参数、结果（图片块里的 blob）都在会话日志里。运行日志：成了 `INFO platform tool done venue=… tool=fetch_media`；`not-found`、`no-item`、`not-fetchable` 和参数不对的 `INFO platform tool refused … why=…`；别的 `WARN platform tool failed … why=…`。
8. **给人看的**：显示名在 `human/{zh,en,ja}.json` 的 `tools`：`fetch_media`「取图和文件」「Fetch media」「画像やファイルを取得」（`subject` 是 `msg`）。

**场所规则和出厂数据**（O-21，2026-10-09；施工单「要定的」三条照推荐定：用的时候看一眼修改时刻、系统的写错了只丢坏的、系统的违规词表放 `system/modules/onebot/`）：写法、怎么套由群聊内核管（`chat.md` 第一条、第八条、第二条第 12 条），读文件是桥的事（群聊内核在第 2 层，不碰磁盘）。不占编号，和「斜杠命令」一样。

1. **在哪**：

   | 什么 | 出厂（资源目录的 `packages/im/data/`） | 系统（im 的配置目录，数据根的 `etc/im/`，I-122） |
   |---|---|---|
   | 场所规则 | `venues.d/*.toml` | `venues.d/*.toml`（07 第二节） |
   | 出厂参数 | `defaults.toml` | 没有：要改写场所规则（`chat.md` 第八条「怎么走」第 3 条） |
   | 违规词表 | `moderation.txt` | im 的配置目录里的 `moderation.txt`：在的话整份替换出厂的（`chat.md` 第七条第 5 条；位置照核心设计 55：包自己的配置放数据根的 `etc/<包编号>/`，核心给 `MIYU_CONFIG_DIR`，I-122 从 `modules/im/` 挪来、旧位置不读，主人那一份由核心 FH-7 搬；不放装进来的包本身那里，重装会整个换掉；核心 SU-5 上起数据根只剩一层，原来在 `system/` 下，I-73） |
   | 判官的说明（O-23 下） | `judge/*.txt`，十三份（`chat.md` 第六条，登记在 `docs/ledger.md`） | 没有：给模型看的字随包走 |
   | 给她看的事实的模板（O-25 下） | `facts/undelivered.txt`（「退信」第 3 条，登记在 `docs/ledger.md`） | 没有：给模型看的字随包走 |
   | 桥的工具（O-26） | `tools/*.json` 的说明，`tool-results/skipped.txt`、`unknown.txt` 答的两句（「提供者和不说话」，登记在 `docs/ledger.md`）；O-31 多三件的说明、答的十三句（「平台工具（一）」第 5 条） | 没有：同上 |

   规则文件是 `venues.d/` 里名字以 `.toml` 结尾、不以 `.` 开头的普通文件（跟着链接）；名字不是 UTF-8 的不认（「施工时定的」第 51 条）。
2. **读**：一份文件照配置文件的读法读（`miyu_store::config_file::read`：超过 1 MiB 不读、开头的 BOM 去掉、不是 UTF-8 不读，`config.md`「怎么走」第二条第 2 条），读不成的变成群聊内核的 `Problem`：原因码照配置的 `unreadable`（带系统的原话）、`too_big`、`not_utf8`，没有第几条规则、键、位置；列不出 `venues.d/` 的也是一条 `unreadable`，文件名写 `venues.d`。规则文件交 `Rules::parse`（出厂的 `Source::Factory`、系统的 `Source::System`，配置项那一份 `Source::Settings`（第 8 条，O-41），文件名不带目录），出厂参数交 `Params::read`，违规词表交 `Moderation::parse_keywords`，判官的说明（O-23 下）照文件名（`JudgeSources` 的格名把 `_` 换成 `-`、加 `.txt`）读成 `JudgeSources` 交 `JudgeTexts::new`，退信的模板（O-25 下）交内核的 `Template::parse`，字段只认 `why`、`detail`、`text`。桥的工具（O-26）：桥答得了的每件照 `miyu_tool::load::spec` 读 `tools/<名字>.json`，答的两句照 `miyu_tool::load::text` 读、试换过字段（`skipped.txt` 不要字段，`unknown.txt` 只认 `name`）。
   - **出厂的**：起来时读一次（`Factory::load`），握手以前，和 `bridge.json` 一样。规则文件单独过一遍 `Rules::parse`（合上系统的以后，被同名替换的那一份不读，单独过才查得全）。有一条问题（警告也算，照 `chat.md` 第八条施工时定的第 10 条）、出厂参数读不出来、哪一份不在或读不成、判官的说明 `JudgeTexts::new` 不收（O-23 下：`violations.txt` 模板写坏了，记一条 `bad_format`，文件写 `judge/violations.txt`，原话是模板的错；不在、读不成的文件名也带 `judge/`）、退信的模板写坏了或者要了别的字段（O-25 下：同样记一条 `bad_format`，文件写 `facts/undelivered.txt`）、桥的工具的说明或者答的两句不在、读不成、写坏了、要了别的字段（O-26：记一条 `bad_format`，文件写 `tools/<名字>.json`、`tool-results/<名字>.txt`，原话照 `miyu_tool::load` 说的），都是打包的错：在标准错误上说 `failure/factory`，接着每一条问题缩进两格一行（`venue/problem`），退出码 1，核心不再重启（`config_error`）。之后放在内存里，跑着不再读（「施工时定的」第 52 条）。
   - **系统的**：出厂的规则文件合上系统的过 `Rules::parse`，坏的那一项、那一条规则、那一份文件照群聊内核的规矩丢，别的照用。系统那一份读不成的照空的用：规则文件照样替换同名的出厂那一份、自己没有规则（和 TOML 写法不对一样整份不用），违规词表照空的（没有词）（「施工时定的」第 50 条）。违规词表：系统那一份在的整份替换出厂的，不在的照出厂的。问题照文件名排，违规词表的在最后。
3. **什么时候重读**（`Venues`）：要用时交进当时的时刻（`Instant`）。离上一次看不到 `bridge.json` 的 `rules_check_millis`（出厂 1000 毫秒）的，照手里的；到了，看一眼系统的两处这一刻的样子：im 的配置目录的 `venues.d/` 里规则文件的列表、每一份的修改时刻和大小，配置目录的 `moderation.txt` 的修改时刻和大小（不在也是一种样子；列不出 `venues.d/` 的记这个目录本身）。和上一次的一样，照手里的；不一样，整份重读系统的（第 2 条）。先记样子再读：读的时候又改了的，下一次看得出来。不监视文件（「施工时定的」第 53 条）。
4. **记运行日志**：每读一次系统的（起来时那一次、变了重读的），每条问题一行 `WARN venue rules problem`（原因码、来处、文件、第几条规则、键、行、原文、为什么），读完一行 `INFO venue rules read problems=<条数>`。没变的不记，不会一条问题每秒记一次。
5. **套场所**（`Loaded::at`）：`Rules::resolve(&venue)` 得出每一项的值和来处，再 `Params::at` 套上规则改的参数。
6. **起来时**：握手以后读一次系统的（第 4 条记运行日志）。O-22 起每一条消息照第 3 条用它套场所（「群消息」第 3 到 6 条，私聊的 `show_ids`）；进站链、主动回复判断、出站随后面的步子（「施工时定的」第 54 条）。
7. **`venue show <场所>`**（「施工时定的」第 55 条）：场所编号照内核的 `VenueId` 再 `Venue::parse` 解，解不出的在标准错误上说 `venue/bad-venue`，退出码 2。读出厂的（出厂的有问题照第 2 条那样说，退出码 1）；向核心要配置项那一层（O-41：照 `start` 的样子连核心，核心没在跑就拉起，`config.get` 取全部、只认这个包的七项），要不到照 `failure/core` 说，退出码 1；再读系统的（不记运行日志），套到这个场所上，在标准输出上印：
   - 规则设到的每一项一行（`venue/entry`：键、值、来处），照键排；值照 TOML 的写法（字带引号、列表带方括号），参数照 `表.项`（`chatty.severity_min`）；来处是出厂或系统、文件名、第几条规则、第几行（`venue/rule`）；配置项那一层只说是哪一项（`venue/setting`：「配置项 im.sleep」；卡片那一层说是哪张卡，O-58 上，`venue/card-*`），O-41）。一项都没有的说 `venue/none`。
   - 接着一句 `venue/defaults`：没列出的参数照出厂的 `defaults.toml`。参数的每一项不印：`Params` 交的是换算好的格，印不回原文；规则设到的已经在上面。
   - 读系统的发现了问题的，一句标题 `venue/problems`，问题缩进两格一条一行（`venue/problem`：在哪、错在哪；在哪照有没有第几条规则、第几行挑 `venue/rule`、`venue/line`、`venue/file`，错在哪一种原因码一句 `problem/…`）。
   - 违规词表不印：它不分场所。

   例子（系统的 `80-test.toml` 给 `qq:group:1` 设了 `rate`、`chatty = { severity_min = 8 }`，`90-bad.toml` 第 2 条规则的 `rate` 写错了；没有卡片，「其他群」关着）：

   ```
   allow = false（卡片「其他群」）
   chatty.severity_min = 8（系统 80-test.toml 第 1 条规则，第 4 行）
   discipline = "chatty"（出厂 50-defaults.toml 第 1 条规则，第 14 行）
   parallel = 1（出厂 50-defaults.toml 第 1 条规则，第 16 行）
   rate = "30/60s"（系统 80-test.toml 第 1 条规则，第 3 行）
   没列出的参数照出厂的 defaults.toml。
   读文件时发现的问题（写错的那一项、那一条规则、那一份文件不用，别的照用）：
     系统 90-bad.toml 第 2 条规则，第 6 行：rate 写法不对："abc"
   ```
8. **配置项那一层**（O-41，`rules/configured.rs`；O-58 上群白名单、白名单以外的群、两档限流挪进卡片，剩睡觉时间、触发词、看得到 QQ 号三项，O-58 补二多去句号，I-26 多模拟真人一条分多条发送（第 5 条规则，同去句号：开着不写，关了写 `outbound = { humanlike = false }`），卡片没设的照它们）：群的五项配置（第一条「对外的样子」的配置表）拼成一份规则文件，交群聊内核和别的一起读（第 2 条），写法、怎么套、写错了丢哪一项都照规则文件的规矩。
   - 名字是 `60-settings.toml`，来处 `Source::Settings`：照文件名排，排在出厂的 `50-defaults.toml` 后面；系统里名字排在它后面的规则文件盖它，排在前面的被它盖；系统里放一份同名的整份替换它（同名的照「出厂、配置项、系统」的先后，`chat.md` 第一条「怎么走」第 1 条）。
   - 一项一条规则，先后固定：群里的触发词、睡觉时间、看得到 QQ 号（O-58 上以前是七条：其他群的限流、白名单以外的群不接话、白名单群接话、白名单群的限流挪进卡片）。没设、等于默认的那一项，规则照写、只有 `match`，什么都不设。规则的先后固定，第几条规则就是哪一项：问题、来处照它说成配置项的键（`key_of`）。
   - 睡觉时间、触发词照原文写进去：字照 JSON 的写法加引号、转义（JSON 的转义都是 TOML 基本字符串认的），不另加依赖。写错的（`im.sleep = "abc"`、带换行的触发词）照规则的规矩只丢那一项：运行日志那一行多一格 `setting=im.sleep`，`venue show` 印「配置项 im.sleep：sleep 写法不对」。
   - 握手交来的照它拼（`Venues::new`）；推来的 `extension.config` 里三项变了的当场整份重读、记运行日志（第 4 条），下一条消息就照新的；没变的不读。
   - **没认出来的配置项**（O-41 补，2026-10-17 网页的会话验 O-41 时提的：限流、睡觉时间在清单里是文字，核心只查长度，写错了照样存进去）：拼出来的这一份自己交群聊内核读，有问题的那几条规则是哪几项（`Configured::misread`：配置项的键，照拼的先后；一条规则只设一项、一项写错只报一处；规则文件写错的不算）。桥手里另记一份三项（`current.rs`，和端口、令牌一起照推送换），后台页的 `status`、状态文件带 `misread`（「后台页」第 2 条、「状态文件」），`miyu im status` 说 `status/misread`（O-41 补二：键换成清单里给人看的名字，照说的语言挑，没写的照 `en`、`zh`、`ja`，清单里没有的照键；几项用 `status/misread-separator` 连），后台页「连接」页 NapCat 那张卡下面画一行（O-41 补二：琥珀色，是提醒，和真出错的红字分开；O-45 补：颜色是 `--warn`，深色下就是 `--gold`，浅色下 `--gold` 掺 35% 的字色压暗，卡片底上对比度约 5:1，原来约 2.9:1 看着发虚）。不挡着不让存：存不存由核心照清单的类型定。

**样子**：桥起来时在标准错误上说一行「在 0.0.0.0:8301 等 NapCat 连进来」（地址照 `im.qq.host`，I-27），照握手回的语言（令牌没设的接着再说 `notice/no-token` 那一句，O-16 补二）；NapCat 连上、断开各一行。

**出错**

| 情况 | 说什么 | 退出码 |
|---|---|---|
| 令牌没设、取不到（O-16 补：不算错） | `notice/no-token`，照常跑，NapCat 连进来 401，设了就通（第 1、2 条，补二） | 不退 |
| 端口被占 | 哪个端口被占了、改 `im.qq.listen` | 1 |
| 握手被拒、握手时管道关了、回应没带 `language` | 连不上核心，带原因 | 1 |
| `hello_seconds` 内等不到握手的回应（从终端跑起来的，O-18） | `serve` 只由核心拉起，用 `miyu im start` | 1 |
| 标准输入读到头、标准输出写不进（核心请它退出、核心不在了，O-18） | 不说，运行日志一行 | 0 |
| 跟核心的那一头崩了、发回话的任务崩了（是 bug） | 出了错、停下，带原话 | 1 |
| 别的原因起不来：听不了、起不了运行时、数据根用不了、`bridge.json` 读不进来、清单里 NapCat 端口的默认值读不出来（O-20） | 起不来，带原话 | 1 |
| 出厂的场所规则、出厂参数、违规词表有问题、不在、读不成（O-21，打包的错；`serve` 握手以前、`venue show`）；判官的说明、退信的模板（O-23 下、O-25 下）、桥的工具的说明和答的两句（O-26）也是 | `failure/factory`，接着每一条问题缩进两格一行 | 1 |
| 核心不收桥的工具（`provide` 被拒，O-26） | 不说；运行日志一行 `ERROR tools not provided`，照常收发消息 | 不退 |
| 核心不收桥登记的方法（`package.methods` 被拒，O-28 上） | 不说；运行日志一行 `ERROR methods not registered`，照常收发消息，后台页调不到方法 | 不退 |
| 系统的场所规则、违规词表写错了、读不成（O-21） | 不说；运行日志每条一行 `WARN venue rules problem`，坏的丢、别的照用 | 不退 |
| 找不到资源目录、给人看的字读不懂 | 这时还没有字可用：`miyu-im: <原话>` | 1 |
| `start`、`stop`、`restart`、`status` 连不上核心（O-18） | 连不上核心，带原因 | 1 |
| 核心拒绝（例如 `restart` 关着的，O-18） | 核心的原话 | 1 |
| 核心那边没有 `onebot` 这个包（清单不在、写错了，O-18） | `status/missing` | 1 |
| `web` 跑不了旁边的 `miyu`（O-28 补） | `web/no-miyu`，带路径和原因（标准错误上） | 1 |
| 用法不对 | 用法（标准错误上） | 2 |
| `venue show` 的场所编号认不出（O-21） | `venue/bad-venue`（标准错误上） | 2 |

**给人看的字**（`serve` 说的在标准错误上；`start`、`stop`、`restart`、`status`、`logs` 的结果在标准输出上，O-18；`venue show` 的也是，O-21；`web` 跑不了 `miyu` 的那一句在标准错误上，O-28 补）：放在包文件夹的 `data/human/{zh,en,ja}.json`（出厂的是 `im/data/human/`，施工 S-6 上从 `software/onebot/` 挪来）的 `said` 里，照核心的格式；核心那一份照 `Human::load` 读，桥的这一份照 `Human::with_dir` 补读（`store/resources.md`「怎么走」第 3 条），说法的编号是 `software/onebot/<编号>`（施工 S-6 上字挪进包文件夹以后编号照旧）；`texts.rs` 只挑哪一句、换进什么字段，换不出来的（是 bug）印出编号和字段、记一行运行日志。`ja.json` 是日文（O-45，2026-10-17 项目主人定；O-8 施工时定的是照英文写，和核心拒绝时的话一样）。握手以前照系统的语言（`zh`、`ja` 开头的照它，别的说英文，和核心照握手的 `locale` 算的一样；O-20 起桥不读配置，不看 `ui.language`），握手以后照核心回的 `language`（`serve` 端口被占那一句也是，O-20）；`start`、`stop`、`restart`、`status` 握手以后照核心回的说，`logs`、`venue show`（O-21）、`web`（O-28 补）不连核心，照系统的语言；换成的那种语言的字读不懂，说一行原话、接着照原来的说。

写法（施工 I-87，照核心设计 47「命令行文案」，2026-10-30 项目主人要求 `miyu im` 的帮助和输出照 Linux 程序的规矩）：

- 报错写在标准错误上：`miyu im: <出了什么事>`，不带句号；警告 `miyu im: 警告：<消息>`；能照着做的办法另起一行 `提示：…`（英文 `hint: `、日文 `ヒント：`），命令用单引号括起来。程序名前缀、「提示：」由 `texts/cli.rs` 拼，字里只有正文。
- 结果行短、动词打头、不带句号（`已启动接入通讯平台`、`已加入白名单：qq:20007`）；`logs` 的标题照 `tail` 写 `==> 运行日志：<路径> <==`。
- 帮助页：`miyu im -h`、`--help` 印总表（`help/main`：`用法：miyu im <命令>`，一条命令一行动宾短语，不列子动作），命令后面带 `-h`、`--help` 的印那个命令的（`help/<命令>`），都在标准输出上、退出码 0。没写命令、不认识的命令、参数写错的报 `cli/no-command`、`cli/unknown`、`cli/bad-args` 加提示行，退出码 2。
- 原话以 `data/human/{zh,en,ja}.json` 为准，这里不再抄。守着它的：`tests/cli_texts.rs`（命令行这些字不以句号结尾、中文里没有「你」「她」、帮助页说明不用「、」串、每个命令都有帮助页）、`tests/texts.rs`（照图纸读、换得进字段）、`tests/stdio.rs`（帮助和写错的各说各的）。

不认识的停下原因照原样印代码。

号没认出来的（没带 `X-Self-ID`、还没来事件）用不带 `-as` 的那一句，不写括号那一段。

**守着它的**（`crates/miyu-im-onebot/tests/`，O-8；假的 NapCat 是测试里的一个 WebSocket 客户端，核心照别的头的测试起一个真的。O-18 起在进程里跑的桥经内存里的管道连核心：测试那一头把握手补上本机令牌、经本机套接字交给核心，核心那一头照常是 `miyu_endpoint::serve`。O-20 起测试那一头还在握手的回应里填上 `config`（照核心拉起扩展时交的样子），要改配置的照推送的样子往桥那一头写 `extension.config`；测试里的核心照出厂的清单拼进包的配置项，和真核心起来时一样）

- 令牌：三种出示法都认；不对 401（差一个字、多一个字、空的也算）；没出示 401。路径不对 404。端口被占了说是哪个端口。（`listen.rs`）
- 算出来的 `Sec-WebSocket-Accept` 放不进头的回 400、不说升级；放得进的回 101，值照 RFC 6455 的例子。（`src/listen/tests.rs`）
- 发回话的任务崩了，交回「出了错」带原话，桥停下；好好结束的接着办。（`src/core/route/tests.rs`）
- 握手的回应没带 `language`：照连不上核心退，原因里写明。假的核心只回 `hello`。（`core.rs`）
- 管道（O-18）：核心关了管道（读到头），桥好好停下；握手不带凭据、报 `onebot`；`hello_seconds` 里等不到回应说 `failure/not-spawned`。（`pipe.rs`）
- 真的程序 `serve`（O-18）：测试当核心，经它的标准输入输出握手：握手不带凭据，标准输出上每一行都是协议的请求；关了标准输入 5 秒内退出、退出码 0；`-h`、`--help` 印用法到标准输出、退出码 0；`web --print` 是用法不对（O-28 下；O-28 补起 `web` 是子命令）。握手交来 `im.web` 的不认、只开 NapCat 的端口（O-28 下）。握手回应交的 NapCat 端口被占：标准错误上只有一句，照握手回的语言（测试的系统语言是英文、握手回中文）说是哪个端口被占，退出码 1（O-20）。（`stdio.rs`）
- 包文件夹（施工 S-6 上）：设了 `MIYU_APP_DIR`（旧名字 `MIYU_PACKAGE_DIR`）的照它，没设、空的照资源目录的 `packages/im/`（`src/package/tests.rs`）；真的程序在资源目录空着、包文件夹在别处时照样读到给人看的字，没交的退回资源目录、印出说法的编号（`stdio.rs`）；正式依赖里核心仓库的 crate 只有 `miyu-client`、`miyu-chat`（`dependencies.rs`）。真核心拉起真桥以后，`human.get` 照中文、英文都写出五件工具的名字（`display_names.rs`）；`provide` 每件带三种语言的 `display_name`（`src/core/provider/tests.rs`）；空白的名字不带、读不懂的那一份是打包的错、没有的不算错（`src/rules/names/tests.rs`、`provider.rs`）。直接跑真的程序的测试照核心拉起它时那样设 `MIYU_PACKAGE_DIR`（`support/spawning.rs`）。
- 真核心拉起真的桥（O-18，测试程序里的核心照出厂的清单拉起硬链接在测试程序旁边的 `miyu-im`）：`start` 以后在跑、NapCat 连得进来、终端管理员私聊来回，`status` 说在跑、NapCat 连着、NapCat 那边的地址、设置在网页里（O-28 下）；`start`、`status` 末尾说设置在网页里，关着的、端口被占停下的也说，`restart` 不说（O-28 补）；`stop` 以后桥退出、端口关了、`status` 说关着；桥被杀掉，核心拉起新的一个，NapCat 重连得上；端口被占，核心停下、`status` 说配置错、带出「端口被占」那一句；`restart` 关着的照核心的原话拒绝。O-20：桥照握手交的端口开监听；不重启，`secret.set` 只换令牌的值、`config.set` 把令牌换成引用别的密钥，新的进得来、旧的 401，照旧令牌连着的那一条断开、用新令牌连回来照样收发（AUD-2）；`config.set` 换 NapCat 的端口，当场换，旧的关了，状态文件和 `status` 跟着说；`config.set` 删了令牌，以后连进来的一律 401。（`spawned.rs`）
- `web`（O-28 补，`web.rs`）：替身的 `miyu`（Unix 上一段 shell、经 `sh` 写，Windows 上一份 `.cmd`）收到 `web --package im`，退出码 7、0 照它的；被信号停下的算 1（Unix）；`miyu` 不在的说 `web/no-miyu`（带路径和系统说的原因）、退出码 1。真的程序（Unix：`miyu-im` 硬链接进 `target/tmp` 的一个目录，替身放在旁边）：跑的是旁边那个、标准输出照原样接着、退出码照它的；旁边没有的照系统的语言说、退出码 1。
- `status` 说的（O-18）：关着、正在起来、在跑（状态文件的进程号对得上才说 NapCat 和地址，对不上、读不懂的不说；设置在哪那一句 O-28 补起不归这里）、退避中（毫秒进成整秒）、停下的每一种原因和标准错误一行行缩进、不认识的原因照原样、不认识的状态；核心那边没有这个包。（`control.rs`）
- 状态文件（O-18）：听上了就写，进程号、NapCat 的端口、NapCat 没连着（O-28 下没有 `web`）；连上以后说号和实现，只从第一条事件认出号的也写，断了说没连着（`status_file.rs`）；推送换了端口跟着换（`apply.rs`：O-28 下照状态文件和后台页的 `status` 看，推来的新端口被占的不换、旧的照旧，令牌换了旧的不收、连着的那一条还在）。
- `logs`（O-18）：只有运行日志的原样印；标准错误有内容的先印它、各带标题；还没有运行日志的说一句；`-f` 接着印新写的行，文件换了从头读。（`logs.rs`）
- 终端管理员的私聊走一遍：假 NapCat 发一条私聊，核心里那个场所会话收到一条 `by` 是终端管理员本人、带 `via` 的消息，命令编号是 `qq:<机器人的号>:<消息编号>:<时刻>`；她回了一句，假 NapCat 收到 `send_private_msg`，字对得上。用核心的测试模型替身。（`private.rs`，下面三条同）
- 同一条消息发两次，会话里只有一条；同一个消息编号、时刻不同的是两条，都送进去、都回。没带 `time` 的照样送进去，命令编号的时刻是 `0`。
- 不是终端管理员的私聊：不进任何会话（终端管理员的会话已经有了也不进），不回话。`venue.session` 回应的 `account` 是桥自己的账号（测试那一头照核心 O-4 中以后的样子改写握手和 `venue.session` 的回应）：不接、不交 `session.send`、`command.run`、不订阅，下一条照样再问；`account` 是别的账号、没带这一格的照常接、照常回。同一个陌生人连发几条，运行日志只记一行（`stranger_log.rs`，自己一个测试程序，装着日志订阅者）。
- 段的数组、CQ 字符串两种格式；只有图片的消息不送。同一个号再连进来，新的顶掉旧的，旧的断开不拿掉新的。
- 陌生人的私聊走真核心那条（核心 O-4 下合了以后补，真核心拉起真桥）：陌生人连发两条，桥问 `venue.binding` 认出不是终端管理员，不问 `venue.session`、不接（I-65；I-71 起核心回 `{"owner": false}`）：主人名下没有这个私聊的会话，不回话，运行日志 `not admin or whitelisted, not taken` 只一行；终端管理员的私聊照常来回。（`spawned.rs`）
- 斜杠命令（O-19，真核心加真桥、假 NapCat）：`/clear`、`/stop` 成了，核心照中文写的回执发回 QQ，她不开新的一轮，会话里记一条 `command.ran`；没东西可清的 `/reset` 回核心「上下文为空。」那一句、什么都不记、不交给她；`/workspace` 不带路径回现在在哪；`/remember 某句` 回核心 `memory_unavailable` 那一句、不交给她；`/xxx`、`/ 你好`、`/` 照普通的话进会话、她回话；同一条命令平台重发两次只执行一次（回执两次）；开头有空白的 `  /stop` 也认；不是终端管理员的 `/stop` 不进任何会话、不回；会话被删了，命令照第 7 条再找、再交一次；`/stop` 打断她还没开口的一轮，不发空的，桥不卡住、下一句照常来回。（`commands.rs`，下面一条同）
- 运行日志（O-19，真核心拉起真的桥）：记 `command ran` 带正名、`command refused` 带原因码，`/remember` 后面的原文不进日志。
- 思考、工具调用不发回去；空的回复不发。（`replies.rs`，下面一条同）
- 桥重启以后，以前的回复不再发一遍。
- 调用等了给的时限（测试给 3 秒，和出厂的不一样）还等不到算失败，到时以前还在等；连接断了在等的算失败；同时在等的几个照 `echo` 各拿各的。（`calls.rs`，钟停住，照停住的钟算）
- 出厂的 `bridge.json` 读得进、数和上面的表一样（O-21 多 `rules_check_millis`，O-23 下多判官的两格，O-23 补多 `judge_persona_seconds`，O-25 上多 `receipt_recall_seconds`，O-25 中多 `queue_expire_seconds`，O-28 下去掉 `web`：再写它是多一格，O-31 多 `binding_seconds`，O-33 多 `message_images`、`fetch_per_turn`、`fetch_seconds`，O-34 多合并转发的四格）；队列写 0、判官的并发写 0、排着的过期写 0、多一格、少一格、不是 JSON、没有文件，都读不进来，说是哪个文件。（`tuning.rs`）
- 三种语言里桥说的每一句都换得出来（O-21 多 `failure/factory`、`venue/`、`problem/` 开头的，O-23 多 `group/rate-limited`，O-28 补多 `web/no-miyu`）；中文照上面的表、字段换进去；日文和英文一字不差；换语言照新的说；握手以前照系统的语言（`zh`、`ja` 开头的照它，别的英文）。（`texts.rs`）
- 文字怎么读出来：别的段跳过；CQ 码去掉，`&amp;` 最后换。（`text.rs`）
- 编号：场所、平台上的人和群聊内核拼的一样（`qq:private:<号>`、`qq:<号>`，解得回原样）；命令编号带时刻，同一个消息编号、时刻不同的两条编号不同；`time` 是整数、写成整数的字符串都认，没带、读不出（`null`、不是数的字、小数）的是 `0`。O-32 多认回来的两样：命令编号的机器人号（加了后缀的也认；自己编的、别的平台的、号不合 `Id` 写法的不认），场所发到哪（别的平台、号不合写法的不认）。（`ids.rs`）
- 起来就订阅（O-32，`followed.rs`，真核心拉起真桥、她照台词说）：桥重启以后群里没人说话，她接着说的照样发进群里，再重启一次发过的不再发；桥停着时她说了两句，过了期限（测试的资源目录把 `queue_expire_seconds` 改成 8）的不补、还在期限里的补发，入队的正文一句不多；白名单成员的私聊同样补发、接着发，再重启一次不补、下一条照常；终端管理员的私聊同样补发、接着发；属主换过的旧私聊会话（对方写进对应表、新会话归终端管理员）不订阅，里面她接着说的不发。纯逻辑的在 `route/backlog/tests.rs`（场所照 `session.created`、机器人号照最近一条人话，别的平台的不认；补来的只是不大于 `upto` 的；期限以内、压线的不算、没回合编号和时刻读不出的不记；同一回合入队过的段不再发、补发了的算进去、提示不算、别的线（支线，O-36）入队的不算）、`projection/tests.rs`（补来的她的话照样交出那一刻的样子、标上补来的）。进程里的桥不是核心拉起的桥，`venue.sessions` 被拒、照旧（`private.rs` 问过的方法多它一个）；测试当核心跑 `serve` 的答 `venue.sessions` 一个都没有（`Served::listed`），核心的替身也答（`fake_core.rs`），`stdio.rs` 的标准输出多它一行。O-32 补（`revived.rs`，测试当核心跑 `serve`，不靠时机）：列出一个会话，订阅时先推补来的（序号 1 到 3）、再推她新说的一句（序号 4），最后才回 `upto: 3`，群里、白名单成员的私聊都照补发那条路发出去、只发一遍；日志里认不出机器人号的，之后推来她的话记一行 `WARN reply dropped why=unknown_peer`，不记原文。
- 换桥以后认新桥（test-pid 补，`replaced_bridge.rs`，纯函数和临时目录里的状态文件，不起真桥）：核心说在跑、状态文件在、进程号是核心说的那个才认，新桥和停掉的同号照样认（Windows 回收进程号，CI run 1840）；文件没有、别的进程号、没有进程号、进程号不是数、核心说不在跑的都不认；`forget_status` 在文件里 NapCat 还显示连着时等、断开了才删、文件不在立刻返回。（`support/spawning.rs`，决定第 235 条）
- 握手交来的配置（O-20）：端口照交来的；没有的、`null` 的、不是 0 到 65535 的整数的照清单的默认值；令牌是字的照它、去掉前后空白，没有的、`null`、空的、不是字的是没有；推来的只换带了的键，别的键不认（O-28 下 `im.web` 也不认）；出厂清单的默认值是 8301，清单不在、没写默认值的读不出来、说是哪个文件；照出厂的清单拼的配置项里写 `im.web` 报不认识的键（O-28 下）。（`settings.rs`）
- 令牌没设（O-16 补、补二，O-20 改）：桥照样起来，端口照开，先说在哪等 NapCat、再说 `notice/no-token`；NapCat 连进来 401；推来令牌，不重启，NapCat 下一次连就通。再换一个：新的连得进、旧的 401，照旧令牌连着的那一条断开（AUD-2）；推来 `null`：一律 401。真的程序 `miyu-im serve` 也这样起来（测试当核心，经它的标准输入输出握手、推送；标准错误、运行日志各一句），推来令牌以后后台页的 `status`（测试当核心发 `method.call`）的 `token` 从 `none` 变 `set`，NapCat 不用重启就连上，`connection.token` 交出值、运行日志里没有这个值。（`no_token.rs`）
- 场所规则和出厂数据（O-21，`rules.rs`，什么时候重读在 `reload.rs`；钟是交进去的时刻，不等）：出厂的读得出、零问题，违规词表 153 个词；出厂、系统两份照文件名的先后套，系统同名的整份替换出厂的，值和来处（出厂或系统、文件、第几条、第几行）都对；名字不以 `.toml` 结尾的、以 `.` 开头的、目录不当规则文件；系统的写错只丢那一项、那一条，读不成的（超过 1 MiB、不是 UTF-8）报出来、照空的用、同名的出厂那份也不用，别的照用；问题照文件名排（读不成的夹在写错的中间也是），`venues.d` 列不出来的报一条、出厂的照用；套场所时参数照规则改；出厂的写错（规则写错、只有一条警告、出厂参数写错、违规词表不在、`venues.d/` 不在）读不出来，交回每一条问题；判官的说明（O-23 下）：`violations.txt` 的模板要了别的字段报一条 `bad_format`（文件写 `judge/violations.txt`，原话带着那个字段），少了一份报一条读不成（`judge/answer.txt`）；改了、加了、删了系统的规则文件，隔够 `rules_check_millis` 的下一次用照新的，没隔够的照旧，没变的不重读；违规词表系统那一份替换出厂的，读不成的照空的，删了回到出厂的。
- 配置项那一层（O-41，`src/rules/configured/tests.rs`、`reload.rs`、`group_settings.rs`）：都没设、照默认交来的什么都不设；三项各设到哪种场所（私聊只有睡觉时间、看得到 QQ 号；O-58 上去掉的四项写着也不认），来处是配置项那一份、第几条规则对得上；引号、反斜杠、`#`、`]]` 这些字的触发词读回原样，带换行、控制字符的整项不收、说是 `im.keywords`；睡觉时间写错只丢那一项、说是 `im.sleep`，别的照用；第几条规则说回哪一项；推来变了的合进来、`null` 回到默认、空的字当没设、别的键不认。推来变了不等隔够就照新的；名字排在 `60-settings.toml` 前面的系统文件被它盖、后面的盖它；推来同样的值不重读。（O-58 上：群白名单、白名单以外的群那一条挪进 `tests/cards.rs`，「场所卡片」。）群聊内核那边（`miyu-chat` 的 `rules/tests.rs`）：配置项那一份同名的盖出厂的、被系统的盖，交进来的先后不影响。
- `venue show`（O-21，`venue.rs`）：印的值和来处、照键排、没有规则的说没有、问题印在后面一条一行，中文一字不差；没有系统规则的只印出厂的；场所编号认不出说 `venue/bad-venue`、退出码 2；出厂的写错在标准错误上说 `failure/factory` 和每一条问题、退出码 1；配置项那一层的来处印「配置项 onebot.…」、写错的问题也这样说，卡片那一层的印「群 2 的卡片」（O-58 上），要不到配置说 `failure/core`、退出码 1（O-41）。真的程序（O-41 起连着测试里的真核心，系统配置写了 `show_ids`；O-58 上数据根里有群 1 的卡片）：`miyu-im venue show` 照系统的语言印、配置项那一层在里面、退出码 0；`serve` 出厂的写错握手以前就退、退出码 1、说是哪条问题；系统的写错照常起来，运行日志里有那条问题。
- 依赖（O-20）：`cargo metadata` 里 `miyu-im` 的依赖（开发依赖不算）没有 `miyu-core`、`miyu-endpoint`（18 第一节「桥不依赖核心的 crate」）。（`dependencies.rs`）
- 群消息（O-22，真核心拉起真桥、假 NapCat，`group.rs`；起核心和桥、读群会话的事件 O-23 挪进 `support/group.rs` 共用）：群消息记进 `qq:<机器人号>:group:<群号>` 那个会话，属主是主人、关在沙盒里（I-71），`by` 是外部身份、`ambient` 真，不开回合、不请求模型（这个群规则写了 `allow = false`：没配判官，别人 @ 她判不了、冲她来的照回会开一轮，O-37）；名字取群名片、没有的取昵称；@ 她记 `mentions_me`、@ 别人进 `mentions`、正文里写成 `@名字`（发过言的照缓存、没发过的问 NapCat、问不到的写号），@全体记 `mentions_all`、正文里不写；引用记 `reply_to`；图、表情包、小黄脸、商城表情、语音、视频、文件各自记对，合并转发、卡片在正文里写占位；规则的 `show_ids` 照写；`managers` 里的人报 `manager`，群里的终端管理员带 `owner`；机器人自己发的不记；规则里睡觉时间盖住此刻的群 `asleep` 真；规则写了不存在的人格的群什么都不记，连发两条运行日志只一行；群里的 `/stop`、`/clear` 终端管理员、管理的人能用，回执发回群里，别人被拒什么都不发、什么都不记（O-47；原来照核心那一句回），管理的人被拒照回那一句（O-47），认不出的 `/xxx` 记成旁听；撤回记 `venue.recalled`（撤的人是 `operator_id`）。只有一张图、只有一个表情的群消息记得进：没有内容块、`venue.media` 对、运行日志没有 `message refused`（核心 O-13 补以后补，`a_message_with_only_an_image_or_a_sticker_is_recorded`）。
- 私聊带上场所的格（O-22，`private.rs`）：`msg`、`name`、`reply_to`、`media`、`show_ids`（照私聊的规则），没有 `ambient`；照旧来回；私聊的撤回记 `venue.recalled`。
- 认段（O-22，`segments.rs`）：每一种段记成什么；编号取哪一格、整数也认；几段引用只认第一段；@ 同一个人两次只进一次；CQ 字符串只读字。认帧（`frames.rs`）：群消息、私聊带上名字（群名片、昵称、空白的群名片）；机器人自己发的不认；两种撤回认出撤的人；缺了号的不认。
- 合并转发（O-34，真核心拉起真桥、假 NapCat 答 `get_forward_msg`，`forwards.rs`）：群里一条转发调 `get_forward_msg` 取、内联的不调，套八层、第九层只留占位（I-255，原来三层）（正文里的 `[forward]` 照旧），记进 `venue.forwards`，她的近况里那一行下面缩进写（名字、正文、记号、套的那一层）；39 条的全放、`more` 不写，600 个字的不截，一条五个转发都展开（I-253，原来 20 条、500 字、4 个），几个的标 `#1` `#2`；四个转发每个头一条套 30 条的转发：200 条全放；一个转发 400 条、每条一千个汉字的放到一行的预算为止，算进 `more`，消息照记、没有 `message refused`（I-255）；取不到的（没放的编号）只留占位、没有 `forwards`，第二个不再调，三行 `forward not expanded`（`failed`、`skipped`、`no-id`）；名字里的换行去掉、正文里的换行和伪造的记录行、`forward:` 字样在她的请求里转义成一行，没名字的写号，号也没有的不放、算进 `more`；终端管理员的私聊只有一个转发也送，正文是占位，那几行接在后面。认段（`tests/segments.rs`）：转发的编号（整数写成字）和内联的消息记下、没编号的也记、正文照旧占位。节点怎么读（`src/onebot/forwards/tests.rs`）：完整消息、`node` 写法、CQ 字符串；群名片空白的照昵称；动作和回应。正文怎么截（`src/core/route/forwards/tests.rs`）：照字符数截，再夹到 4096 字节、截在字的边界上，`forward_chars` 调到 2000、全是 4 字节的字也正好 4096 字节。转发里的图（I-75，`tests/forwards.rs`）：一条自己带一张图、一个没内联的转发（第一条带图、第二条套着内联的转发再带图）：转发里的两张记 `index` 2、3，近况里写 `[image #2: …]`；她照 `msg` 和 2、3 取回两块图片块，取的时候现读转发（`get_msg`、`get_forward_msg` 再调），两张都先照地址下，下不下来的那张照编号 `get_image`；4 答 `no-item`、`count` 是 3。编号怎么数（`src/media/numbered/tests.rs`）：接着自己带的、每条先数带的再数套着的、编号不合写法的不数；没内联又取不到的转发它和后面的都不编、找的停在数到的地方。
- 引用的那一条的内容（I-238，真核心拉起真桥，`tests/quoted.rs`）：她没见过的那一条（假 NapCat 答 `get_msg`，里面内联一个转发）记进 `venue.quoted`、转发照样展开，她的近况里写在 `reply-to: msg=950` 下面、再缩进一层；她的日志里已经有的照样取、照样交，近况里照旧只写编号；NapCat 找不到的、别的群的不写，各一行 `quote not fetched`（`failed`、`elsewhere`）；Telegram 引用桥没收到过的一条，照 `reply_to_message` 写进 `quoted`、近况里写在下面，不另调 Bot API。
- 下载的回执（I-247，真核心拉起真桥，`tests/download_receipt.rs`）：终端管理员私聊里她用 `qq_send_file` 传了一个文件，对方推来只带这个文件（名字、字节数一样）的私聊消息，记一行 `download receipt, not taken`、不进会话、不开一轮；真发来别的文件的、再说一句的照常开一轮。`sent_files/tests.rs`：只带一个文件的才认，带了字、@、引用、两样的不认；字节数、场所、期限对不上的不算；每个场所只留最近 16 份。
- 戳一戳（I-248，真核心拉起真桥、假 NapCat 推 `notice`/`notify`/`poke`，`tests/poke.rs`）：终端管理员私聊里戳她开一轮，会话里那一条没有字、带 `poke: true` 和后缀；群里戳她的交判官（施工 I-278 下），没配判官判不了只记下（终端管理员戳的也是），@ 她的照回；关了主动回复判断的群里戳她直接开一轮，回话不引用、不贴表情，不写 @ 了她；群里戳别人的不进会话。`onebot/poke/tests.rs`：戳她的认成私聊、群里的一条（编号比 32 位整数大），戳别人的认成一件事，私聊戳别人、她自己戳的不认，后缀取动作后面的字。
- 私聊里引用的那一条的内容（I-245，真核心拉起真桥，`tests/quoted_private.rs`）：终端管理员私聊里引用他自己说的一条，记进 `venue.quoted`、近况里写在 `reply-to` 下面；引用她自己说的一条也带；别的私聊的、群里的不带，各一行 `quote not fetched`（`elsewhere`）；Telegram 私聊里引用她先前说的一条，照 `reply_to_message` 写进 `quoted`、近况里写在下面。
- 群成员的名字缓存（O-22，`members.rs`）：记下的取得到，过了 `member_names_seconds` 的取不到；按群分开；`get_group_member_info` 回的群名片空白的取昵称。
- 她在场所里叫什么（I-38）：`group_card` 通知认成 `Event::Renamed`、清掉的是空的、别的通知不是（`onebot/renamed/tests.rs`）；`my_name` 同 `name` 的洗法（`fields/tests.rs`）；群消息带她的群名片、改了群名片的下一条带新的、别人的不碰她的、清掉的下一条重新问（`tests/my_name.rs`）；群消息、私聊的格带上 `my_name`（`group.rs`、`private.rs`）。
- 场所的格的洗法（O-22，`src/core/route/fields/tests.rs`）：只写有的、真的格；名字去掉控制字符、截到 64 个字符（带的东西的 200），空白的不写；引用、带的东西的编号不合的那一格、那一样不记，消息照记。场所规则套到这一条上（`src/core/route/applied/tests.rs`）：人格、预设、工作区照规则带、没设的不带；`managers` 里有的是管理的人（别的平台的同一个号不算）；`show_ids`；睡觉时间盖住此刻的睡着，没盖住、`off`、没设的醒着。
- 群里叫她（O-23，真核心拉起真桥、假 NapCat、模型替身，`called.rs`）：终端管理员 @ 她、叫她的名字（触发词开头）、引用她发过的消息，各开一轮（`turn.started` 的 `cause` 是消息的命令编号加 `/respond`、`triggers` 是那一条），她的回话原样发回群里（O-47 起不转纯文本、末尾的 `。` 去掉），记 `venue.delivered`（线是这个群的会话、回合、回的人是终端管理员、NapCat 回的编号、那一段字）；每一条都记一笔判断，`cause` 是消息的命令编号加 `/decided`，没条件的、终端管理员 @ 她的 `body` 和图纸一字不差；别人的 @ 走 `judge`，照剧本回的核心没有一次性入口、回 `no_model`，判不了、再问一次（`judge` 是 `{mode: reply, tries: 2, millis, unjudged: refused, detail: no_model}`，O-23 下），冲她来的照回：结论 `reply`、开一轮、回的人是他（O-37 起，原来只记下）；睡觉时间里别人冲她来只记下（`record_only`、`asleep`），终端管理员照回；终端管理员连发两条，正在跑的一轮并进去（`turn.joined`），只开一轮；同一条消息平台重发不再判；原文不进运行日志。
- 限流和重启（O-23，`called_limits.rs`）：规则 `rate = "1/1h"`，别人 @ 她开的一轮（群里 `judge_called = false`；施工 I-33 以前测试以人的身份经 `session.respond` 代判官开，核心 Y-2 起人碰不到场所会话）发回群里，满了以后终端管理员照回；握手交来的白名单成员冲她来不受限流（`pass`）、不过判官、照回（`standing: whitelisted`、`route: commit`、没有 `judge`，O-27；O-23 下原来只记下）；别人冲她来只记下（`record_only`、`rate_limited`；O-47 起头一回也是，不发提示、群里什么都没收到），再来也只记下；桥重启以后照日志重建：别人冲她来照旧只记下，终端管理员引用她重启以前的话照样认得、回，以前的回复不再发一遍；改了白名单（`config.set` 写 `im.whitelist`），运行日志记 `whitelist changed count=2`，新加的人从下一条起冲她来照回。
- 她的话照发的先后记（O-23，`called.rs`）：假 NapCat 把拆成两段的一句话的回应倒着回（后发的先回、隔 300 毫秒再回先发的），`venue.delivered` 照发的先后记、编号对得上。
- 投影（O-23，`src/core/route/projection/tests.rs`）：带 `owner` 的是终端管理员、没收过的不是；回合去掉触发的人全是终端管理员或白名单成员的，没有触发的、有一个别人的照算，白名单成员照交进来的名单；这一轮回的人并进 `turn.joined` 的、不重，别的回合的不算，完了以后是空的；核心为并进去的那几条接着开的一轮（`trigger` 指向那条 `turn.joined`）回的人照它找回，回合的触发的人也是，指向别的的照旧是空的（O-23 下）；她的回复同一轮的并成一笔（时刻取第一条、回的人取并集），编号都记下；只认限流的提示；不大于 `upto` 的她的话不交出来，重的、更早的不收，掉队再补的 `upto` 只往后挪。判过要回的（O-23 下）：结论是回的才算，发的人、时刻照最后一条，前面几条是接过的，认不出的条件不要；开了收它们的那一轮照旧算，并进同一轮的也是；别的一轮完了不算，收了它们的那一轮完了就回完了，还没进哪一轮的照旧算；判的那几条读不出、最后一条没收过的不算。
- 判一条（O-23，`src/core/route/decide/tests.rs`，参数照出厂的 `defaults.toml`）：终端管理员、白名单成员冲她来回，`body` 和图纸一字不差（`standing` 写 `admin`、`whitelisted`，O-27）；没条件的只记下；别人冲她来的问判官打分、只有违规旗的只查违规（O-23 下）；终端管理员没冲她来的只记下；限流满了别人冲她来头一回提示（没有条件、没有路）、提示过了只记下、不冲她来的只记下、白名单成员和终端管理员不受限流，额度满了冲她来照回、不问判官（O-27），抽样必中的也不抽（O-23 下）；睡着的别人只记下，终端管理员、群里的白名单成员照回（O-27）；不让叫的只记下，群里的白名单成员也是。
- 线路规程和顶替（O-23 下，`src/core/route/decide/follow_tests.rs`、`discipline/tests.rs`）：四种的写法读得回来，没设的、认不出的（大小写不同、空的）照 `chatty`；`chatty`、`every-message` 留全部条件，`when-called` 只留冲她来、违规旗，`wake` 只留冲她来、续聊、违规旗，加分照原样；只有 `chatty`、`when-called` 看顶替；`chatty` 照群聊内核走路，`when-called`、`wake` 只有违规旗的只查违规、和别的一起的和别的有条件的开一轮，`every-message` 有字的都开一轮（只有违规旗的也是）、只有图的只记下；`when-called` 冲她来直接回、没叫她的只记下、只有违规旗的问判官只查违规、额度满了不问只记下（`rate_full`）、冲她来又有违规旗的照回。顶替：前一条判过要回的接过去（`supersede.inherit`、条件是前一条的、`commit`），`when-called` 也接、`wake` 不接；还在判的几条一起问判官（判的是那一条接过的、那一条、这一条），终端管理员补一句 @ 她的几条一起回；正好 7 秒以前的不算，差一毫秒的算。
- 判断的 `body`（O-23 下，`src/core/route/body/tests.rs`）：问了判官的写全模式、几次、多久、模型、五维、`should_reply`、`to_bot`、`severity`（没查的不写）、`reason` 和算分的每一项，分够的回、不够的只记下；判不了的六种（`queue`、`timeout`、`refused` 带原因码、`unreadable` 带 `no_object`、`no_severity`、`dimension:<名字>`）都没有分，只查违规的只记下；判不了的主触发是冲她来的回（合起来的条件里冲她来排在后面的也是），续聊、刚说过话、只有违规旗的只记下，读出来了的冲她来的分不够照样只记下，读出来了、没算分的只记下（O-37）；额度满了的只写模式和 `rate_full`；接过的、放下的那一条；条件的五种写法读得回来，认不出的读不回。
- 问一次判官（O-23 下，`src/core/route/ask/tests.rs`；核心那一头是测试，钟停住）：先 `venue.records {session, msg, count: 20}`，再 `model.call`：`purpose` 是 `judge`、`max_tokens` 400、没写模型的不带、两条消息，system 照出厂的说明拼（不带人格、门槛换进去、只查违规的换那一份），user 夹着记录、这一条、base64 解出来的字（没有的不夹）；包在代码块里的回答读得出，模型记成 `<供应商>/<模型>`；记录的条数照参数，写了模型的带上；读不出、核心拒了、等不到的再问，几次照 `retries`，交回最后一次的为什么、回过的那一次的模型；打分等 60 秒、只查违规等 120 秒，等不到的再问一次回了的照用，晚来的丢掉；名额满了等 15 秒还没有的不问（`queue`、0 次），10 秒有了名额接着问、耗时从交出去算；记录被拒的不再问；核心断开了交回空的。
- 判官带的人格（O-23 补，`src/core/route/ask/persona_tests.rs`；同上，钟停住）：有人格的先拿记录、再 `persona.read {persona, prompt: "persona"}`，原文夹在 `persona-open`、`persona-close` 中间、紧跟着 `system.txt`；60 秒里同一个人格不再读，到了 60 秒再读，别的人格另读；`text` 是 `null` 的不带、照样记下；读不到的（`unknown_persona`）照样问判官、不带、不记下，下一次再读；没给人格的不读；读的时候核心断开了交回空的。
- 并着发的调用口（O-23 下，`src/core/caller/tests.rs`）：两个一起等，后发的先回，各拿各的；推送、跟核心的那一头的回应、核心发来的请求原样交回，没人等的回应丢掉；不等了的编号拿掉、晚来的丢掉；读的一头停了，等着的和再来的都断开；管道关了断开。
- 问判官（O-23 下，真核心拉起真桥、假 NapCat、她照剧本说、判官那一次发到本机回环上的假服务器，`judged.rs`）：别人 @ 她判官说回就回、说不回只记下；没人叫她、什么都不成立的只记下、不问判官（I-88）；只有违规旗的只查违规（system 照 `moderation-only.txt`），严重程度 8 照回；`ext.im.chat.decided` 的 `judge`、`score` 每一格对（冲她来的免冷静：0.9 + 0.2 + 0.3 对 0.8）；判官看到的是一条 system、一条 user，照出厂的说明拼，没配判断模型的写旁路请求 `judge`（I-42，测具的 lite 池是空的，核心退到会话的模型），最多输出 400；两次都读不出的判不了（`unreadable`、`no_object`、两次），冲她来的照回（O-37）；头一次少了几维的再问一次回；判官一秒内没回的不等了（`timeout`、一次、没有模型），冲她来的照回，晚到的回答丢掉、不另开回合；理由、原文不进运行日志，判不了的另记一行 `not judged`；判官在判（30 秒才回）的时候，别人说的一句 10 秒内记进、判完（核心的 `model.call` 在后台答，施工 8-20 补）。
- 判官带人格（O-23 补，`judged_persona.rs`，同上，真核心的系统区装上样本人格）：规则给群设了样本人格 `engineer`，判官的 system 开头是 `system.txt`、`persona-open.txt`、样本的人设、`persona-close.txt` 接着；设了人格、又写了 `judge = { persona = false }` 的群不带；无人格的群不带；会话造好以后人格删了的不带、照样问，运行日志有一行 `persona not read`。
- 顶替（O-23 下，`superseded.rs`）：别人 @ 她、判官说回，她还没开口他补一句没 @ 的：接过去，并进她这一轮（`turn.joined`，`cause` 是补的那一条加 `/respond`），判断和图纸一字不差，不再问判官；判官还没回他就补一句：放下前一次，两条一起问（判官看的这一条是后一条，前一条在记录里），回了，一轮的 `triggers` 是两条，判断只有一笔（`msgs` 两条、`supersede.rejudge`），前一次晚回来的说不回丢掉、不记判断。
- 线路规程（O-23 下，`disciplines.rs`）：`every-message` 有字的开一轮、只有图的只记下；`when-called` 没叫的只记下、@ 她开一轮、她还没回完补的一句接过去、有人说了违规词没叫她：问判官只查违规（system 照 `moderation-only.txt`），判官说严重程度 2 不回、8 才回；`wake` 没叫的只记下、唤醒词开一轮、她还没回完补的一句不接、她回过的人接着说开一轮（续聊）、别人接着说不算（刚说过话不算）；判官只为那两句违规的问过。
- 白名单成员的配置（O-23，`settings.rs`）：`im.whitelist` 字的列表照收，列表里不是字的不要，没有、`null`、不是列表的是空的；旧键 `im.trusted` 不认（O-27；核心那边 核心的 `crates/miyu-core/tests/settings.rs` 守着清单里是 `im.whitelist`、写 `trusted` 报不认识的键）。
- 白名单成员（O-27，真核心拉起真桥、假 NapCat，`whitelist.rs`）：白名单成员私聊她每一条都开一轮、她的话发回去，会话关在沙盒里、照场所规则的预设造；陌生人的照旧不进会话；终端管理员的私聊不照规则造；`config.set` 把他从白名单里删了，下一条不接。白名单成员加好友，桥调 `set_friend_add_request {flag, approve: true}`；陌生人的、群邀请不调，运行日志各记一行，标记不进日志。睡觉时间里别人 @ 她只记下、白名单成员 @ 她照回（`whitelisted`、`commit`、没有 `judge`）；醒着的群别人 @ 她照旧问判官（没配判官，判不了、照回，O-37）。
- 可信的人直接叫她（I-286，核心 SEC-9，真核心拉起真桥、假 NapCat，`trusted.rs`；`Decision::direct` 的纯逻辑在 `decide/direct_tests.rs`）：同一个群里别人、白名单成员、终端管理员依次 @ 她，白名单成员的话记成 `by.trusted`、别人和主人的不带；核心运行日志的 `turn trust` 依次是 `member`、`trusted`、`owner`。`when-called` 下戳她、别人冲她来的都不担保直接叫她。
- 卡片的沙盒开关（I-287，核心 SEC-10，真核心拉起真桥、假 NapCat，`sandbox.rs`；`Wanted` 的纯逻辑在 `policy/tests.rs`）：会话造好以前卡片就关了沙盒，造会话时带上（`session.created` 的 `sandbox: false`），群友 @ 她的一轮 `turn trust` 是 `unsandboxed`；存卡开回来记 `session.policy_changed {"sandbox": true}`，群友那一轮回到 `member`；再关掉又是 `unsandboxed`。造会话时带上的不再另记。
- 私聊带「关于你」（O-39，`profiled.rs`）：进程里的桥（转接记下 `venue.session` 的参数）里，终端管理员的私聊带 `profile: true`，白名单成员的私聊、群的没有这一格；真核心拉起真桥、假 NapCat：个人设置写了 `profile.name`、`profile.about`，终端管理员私聊发一句，模型收到的 system 里有 `<user>` 那一块，白名单成员的私聊没有。改之前两条都是红的。
- 认请求（O-27，`frames.rs`）：加好友认出号和标记（号写成字也认），群邀请认出群和邀请的人；入群申请、没带标记、空的标记、没带号、别的种类不认。
- 出站链（O-25 上，真核心拉起真桥、假 NapCat、她照台词说，`outbound.rs`；台词能在一次回复里既说话又调一件不存在的工具、能等测试放行再说，`support/speaking.rs`）：漏进正文的工具调用清掉、照剩下的发；整条括号旁白、只有空白和零宽字符、整条是工具调用的不发，运行日志各记一行 `why`、不记原文；同一轮说了两遍一样的（前一句记下了再放下一句）只发一次、只记一笔 `venue.delivered`，她连着说的后一句引用；隔了 4 条别人的话以后回，第一段是引用（编号是终端管理员那一条的）加字，后面几段只有字；@ 隔一秒就够的群里，刚说完紧接着回两样都不带，过了一秒多、期间别人说过一句，第一段是 @ 终端管理员、一个空格、字，只隔一条不引用；私聊（进程里的桥）的回话只有一个文字段，同一轮重复的那一句不发。
- 群里的命令回执撤回（O-25 上，O-47 改，`receipts.rs`）：终端管理员私聊的被拒的那一句不撤；群里终端管理员的 `/stop` 回执不在 `im.recall_receipts` 里、不撤；别人的 `/stop` 被拒什么都不发；有人说过话以后 `/clear` 成了的回执、再 `/clear` 被拒的那一句都撤，撤的是 NapCat 回的编号（两个一样等 3 秒，照编号比）；运行日志两行 `receipt recalled`，发命令的消息不撤；`config.set` 把名单改成空的，`/clear` 成了也不撤。假 NapCat 把撤回另放一处，不插进别的测试等的动作里。
- 撤回执（O-25 上，`src/core/route/receipt/tests.rs`，钟停住）：NapCat 回了编号以后，差一毫秒不到时候不撤，到了撤的是那个编号；那时没连着的不撤（没回编号的不撤，O-25 中挪到 `sending.rs`，照回应算成什么在 `queue/tests.rs`）。
- 投影交给出站链的（O-25 上，`src/core/route/projection/outbound_tests.rs`）：她回的那一条是触发的最后一条，并进来的换上，编号、发的人、时刻都对，这一轮完了是空的；那之后隔了几条，发它的人自己补的不算，她回别的话发出去的算（I-162）；群里最后一条是不是她的照序号比，发出去到回执之间进来的人话算在她那一段以后，上一轮的回执晚到、下一轮她已经说了话的照上一轮说的序号（I-74），主线发来的照回执的序号；这一轮发出去的换了回合就清，晚到的上一轮的不算，别的回合的不给。
- 出站（O-25 上，`src/core/route/outbound/tests.rs`，参数照出厂的）：群里本来想要两样，过了多久从那一条记下算；没有她回的那一条两样都不要，没有编号的不引用；隔了 4 条第一段引用、隔了 15 秒有人说过话 @、紧接着两样都不带，去掉末尾的句号、不转纯文本再拆（O-47）；私聊两样都是假；丢了的四种原因和名字；清理以后照剩下的拆；私聊这一轮发出去的换了回合就清。
- 测试程序旁边链桥（O-25 上顺手修，`linking.rs`）：八个线程同时去链同一个、一连二十轮，都成，链出来的是同一个文件。
- 出站队列（O-25 中，真核心拉起真桥、假 NapCat，`queue.rs`；假 NapCat 的应答挪进 `support/answering.rs`，多一种发消息一律回失败的 `refusing`）：群里她的一句拆成两段，每段先记 `queued`（`{kind: reply, text, line, turn}`，`line` 是这个群的会话、`turn` 是这一轮）、再记 `venue.delivered`，入队的序号在送达前面；NapCat 回失败的记 `failed {queued, why: rejected, detail}`，`detail` 去掉空白、截到 200 个字符，不记送达，运行日志 `reply not sent … why=rejected`；她被禁言（禁 600 秒）记 `muted {until}`（本机此刻加 600 秒），禁言时终端管理员 @ 她只记下（`record_only`、`muted`），主线经 `session.respond` 开的一轮她的两段排着（`reply waiting … why=muted`），解禁的通知来了照先后发、`unmuted` 的 `body` 是 `{}`，解禁以后终端管理员 @ 照回；禁言改短成 1 秒（再推一次 `ban`），到了自己发、不另记 `unmuted`；别人被禁言、全员禁言、没带秒数的不认，禁她的才认；禁言时排着没发的也算这一回合说过的：差个标点的一句不入队，解禁以后照先后发那两句。
- 出站队列要等的（O-25 中，`queue_waits.rs`；测试的资源目录是一份拷贝，`queue_expire_seconds` 改成 1，`support/mod.rs` 的 `Home::spawning_tuned`）：禁言着排过了期限记 `failed {queued, why: expired}`，解禁以后不发；断着排过了期限同样，连上以后不发；断着时她的话排着（`reply waiting … why=disconnected`），连上了发，入队在送达前面；桥重启：断着时入队了的那一句不补发、不另记，群里来一条消息、桥从头订阅以后，她差个标点的一句照日志算重复、不发，最后一句照发；私聊（进程里的桥）断着时排着、重复的那一句不入队，连上了照先后发，`queued` 的 `line` 是私聊的会话。
- 回执入队（O-25 中，`receipts.rs`）：群里的回执、被拒的那一句、私聊的回执都记 `queued {kind: receipt, text}`（O-47 起不再有限流提示）。进程里的桥私聊来回一次，问核心的是 `venue.session`、`subscribe`、`session.send`、`events.append`（`private.rs`）。
- 出站队列的纯逻辑（O-25 中，`src/core/route/queue/tests.rs`，钟停住）：门开着的照入队的先后交、关着的留着、交完了不再排；入队时刻加期限不晚于此刻的作废（门关着也是），差一毫秒不算；过期的先交出来、没过期的照交；会话各排各的；该醒的时刻是最早的过期、禁言到期的时刻，没排着的不醒；禁言到此刻加几秒，超出范围的没有；回应算成什么：成了带 `message_id`（整数、写成整数的字），回了失败是 `rejected`、带去掉空白截到 200 个字符的原因（空的、没有的不带），等不到 `timeout`，断了 `disconnected`。
- 模拟真人一条分多条发送（I-26）：`queue/tests.rs` 带停顿的没到点不交、排在它后面的也不抢先，该醒在它到点的时刻，停顿从前一段最早交的时刻接着算，门关着时到了点的不算醒（不空转）；`tests/humanlike.rs`（真核心拉起真桥、假 NapCat）她一句话照 `bubbles` 拆成两条，群里先后两条，引用、@ 只在第一条，第二条照停顿晚发，配置项关了的一条发完；`tests/site_settings.rs` 网页读到出厂开、改得了；`src/rules/configured/tests.rs` 关了的拼成第 5 条规则、群和私聊都套上，和去句号各一条不互相盖。
- 投影（O-25 中，`src/core/route/projection/outbound_tests.rs`、`projection/muted_tests.rs`）：这一轮发出去的照入队的算，只有回执的不算，换了回合就清、晚到的上一轮的不算；桥先算上的，日志推来同一段不重复算；禁言到 `until` 为止（到了不算），解禁了不算，再禁一次、改短了照最后一条，读不出 `until` 的不改；桥重启补来的（`upto` 以内）照样。
- 禁言的通知（O-25 中，`frames.rs`）：禁她的认成禁言（号、秒数写成整数的字也认），`lift_ban`、禁 0 秒认成解禁；禁别人、全员禁言、没带秒数、负的、别的种类不认。
- 退信（O-25 下，真核心拉起真桥、假 NapCat，`undelivered.rs`；她照台词说的替身记下每一次请求）：NapCat 回失败的她的话，记了 `failed` 以后会话里多一条 `context.injected`（`kind` 是 `undelivered`，命令编号是 `<入队那一条的序号>/note`，写着 `why`、`detail` 和那一段的开头），带这一轮的回合编号，她这一轮的下一次请求里有它；一段一块，同一段只退一次；群里的回执失败了不退；私聊的也退。排过了期的（`queue_expire_seconds` 改成 1）写 `expired`、`detail` 是空的，她下一轮开头看到；那一段长的只带头 30 个字符。拆成几段的一句（I-26，场所规则开着 `humanlike`；别的几个退信测试关着它，好照整句比）一起过期：每段一条 `failed`，退信只一块、写着头一段的开头，下一轮的请求里只有它。
- 退信的模板（O-25 下，`undelivered.rs`）：出厂的读得出、字段是 `why`、`detail`、`text`；写坏了、要了别的字段的起不来，问题的文件是 `facts/undelivered.txt`。
- 贴表情（O-25 下，真核心拉起真桥、假 NapCat，`reactions.rs`；假 NapCat 把 `set_msg_emoji_like` 另放一处，不占发出去的编号）：终端管理员 @ 她，那一条先贴上（`{message_id: "<编号>", emoji_id: "289", set: true}`），她回了第一段（这一轮还没完）摘掉，这一轮完了不再摘；续聊她的贴；顶替接过去的，前一条当场摘、贴到新的那一条；判官在判时补的一句（两条一起判、判官说回）贴在后一条上，在判的时候不贴；她一直不回（`reaction_seconds` 改成 1），到时候摘，后来回了不再摘；判官说不回的、只查违规判下来要回的、刚说过话判下来要回的不贴（I-88 起只查违规那条代替抽样让她先说话）；运行日志 `reaction set`、`reaction removed`。
- 贴着的几条（O-25 下，`src/core/route/reaction/tests.rs`，钟停住）：推来的 `turn.started`、`turn.joined` 记下进了哪一轮，那一轮的 `venue.delivered`、`turn.ended` 发摘的信号，别的轮的、别的会话的（序号、回合编号各数各的）不发，没进哪一轮的不发，同一条只发一次（O-36：支线和主线回合编号撞上的，照 `(line, turn)` 认，不串）；贴、等、摘的任务：信号来了或者到了时候摘一次，经那时的连接，贴不上的不摘，信号的一头放下了（桥在停）不摘。
- 提供者和「不说话」（O-26，真核心拉起真桥、假 NapCat、她照台词说，`skipped.rs`）：群会话、私聊会话的工具面里有 `skip_reply`，本机的会话没有；她在群里的一条回复里说一句、接着调 `skip_reply`：那一句不入队、不发，工具结果是 `skipped.txt` 那一句、不算出错、带 `end_turn`，这一轮只请求一次、照 `completed` 结束，`by` 是那一次调用，运行日志一行 `why=skipped`；下一轮照常发，模型替身收到的请求里有那一句（O-38 以前这一轮接着请求，以后说的也不发）；这一轮调用以前已经发出去的照旧；私聊也是。核心不收桥的工具（资源目录抄一份，说明的参数改成不是对象）：运行日志一行 `ERROR` 的 `tools not provided`、带 `reason=bad_tool`，私聊照样来回。
- 不说话就结束这一轮（O-38，真核心拉起真桥、假 NapCat、她照台词说，`skip_ends.rs`）：她那次请求压着时终端管理员又 @ 她、并进这一轮，放行以后她调 `skip_reply`：这一轮照 `completed` 结束，核心由那条 `turn.joined` 接着开下一轮，她在新一轮里的回答发到群里，一共请求两次；同一条回复里 `skip_reply` 和 `poke` 一起调：戳照常到 NapCat、结果成了、也带 `end_turn`（施工 I-278），`turn.ended` 在两件结果后面，只请求一次。
- 答核心的请求（O-26，进程里的桥，`provider.rs`）：桥连上核心头一个发的是 `provide`（本机套接字上的核心回 `not_a_provider`，照样收发）；推来的 `tool.call`：`skip_reply` 回 `skipped.txt` 那一句、`error` 是假、`end_turn` 是真（O-38），不认识的工具回 `error: true` 和 `unknown.txt` 填上那个名字，编号原样；别的方法回 -32601、`unknown_method`；`tool.cancel` 不回，之后照样答。出厂的说明、答的两句读得出；说明写坏了、答的那一句要了别的字段、不在的起不来，问题的文件是 `tools/skip_reply.json`、`tool-results/<名字>.txt`。
- 工具面预算（O-26，`budget.rs`；O-31、O-33 改）：`im/data/tools/` 一件一份说明，五件（`fetch_media`、`mute`、`poke`、`recall`、`skip_reply`），合计不超过 1327 字节（`10-自带软件.md` 第九节）。
- 平台工具（二）（O-33，真核心拉起真桥、假 NapCat 答 `get_msg`、`get_image`、`get_file`（`support/answering.rs` 的 `stock_message`、`stock_file`）、本机回环上的假 HTTP 服务器给图、她照台词说，`media.rs`，夹具在 `support/media.rs`）：旁听的那条不取；终端管理员引用它、@ 她，两条的图都到了她的请求里（名字 `msg-<编号>-<第几个>`，引用的在前），一条走 url、一条走 base64，近况那一行写着大小、`#n`，blob 在主人名下；`fetch_media` 取图交回图片块（宽高、名字对，blob 在主人名下：她看得到，I-71 起桥传的、会话属主都是主人）、取文件写进 `qq-files/<编号>-<第几个>-<名字>` 回路径、小黄脸和语音取不了、没有的编号和别的群的回 `not-found`、第几个超了回 `no-item`（带几样）、QQ 回失败照原话、一轮第五次照常取（I-254）、同一个文件再取换成新的、名字里的 `../` 和开头的点洗掉、视频照 NapCat 的 `file_name` 起名、没有临时文件留下、`qq-files` 换成文件以后回 `not-saved` 不写；私聊只有图的照交带图、私聊的工具面有 `fetch_media`（O-35 起）。O-35（`tests/private_media.rs`）：私聊带图带文件的一条，图当原图交进来、`media` 里那一样记 `shown`，请求里正文后面一块 `[msg=…] [file #2: …]`、没有 `[image`；私聊里 `fetch_media` 取文件写进终端管理员的工作区、取图交回图片块，指到别人的私聊、他在群里说的回 `not-found`、那两样没去取也没写，第五次照常取（I-254）；只带文件的、取不到图又没字的照送、记号在最前、没交原图的不写 `shown`；群里指到一条私聊的回 `not-found`、只问了 `get_msg`。
- 取到手、存下来（O-33，`src/media/tests.rs`）：url 连不上换路径，路径不是文件、base64 坏了都说为什么，一样都没有说没有；文件名去掉 `/`、`\`、Windows 不许的字符、控制字符、开头的点和空白、结尾的点，留 80 个字符，洗完是空的不接；只写进 `qq-files/`，再取换成新的、不留临时文件；`~` 换家目录，`~别人`、相对路径、没有的工作区不写；`qq-files` 是指到外面的链接的不写，文件名那里是链接的换掉链接本身、外面的文件不动（这台机器建得了链接才测）；名字不是一段的不写。
- 取东西的动作（O-33，`src/onebot/media/tests.rs`、`tests/segments.rs`、`src/core/route/fields/tests.rs`、`src/core/route/fetching/tests.rs`）：`get_msg`、`get_image`、`get_file` 的参数；回应里 url（只认 `http`、`https`，大小写都认）、本机绝对路径（`file://` 去掉，同一个只算一次，相对的不认）、base64（`base64://` 去掉，空的不算）照先后；段的大小照 `file_size`（字、整数都认，负的、小数、带单位的不认），怎么取照段；`size` 写进场所的格，0 也写；`fetch_media` 的 `msg` 只认整数（字也认），`index` 不写是 1、写错的是 0；一轮到了上限的不给，换一轮从头数，主线没在跑的也数。O-35：取到的那一条要在这个会话里（群里这个群的、号写成字也认；私聊里 `private`、这个人的号，他在群里说的、别人的、她自己发的不认）；交了原图的第几个照号记 `shown`，没有那一样、没有 `media` 的不动。
- 平台工具（一）（O-31，真核心拉起真桥、假 NapCat、她照台词说，`platform.rs`，夹具在 `support/platform.rs`；夹具的群谁 @ 她都直接回（`judge_called = false`，不限流、不贴表情），叫她做的那一条前面加一个 @ 她（施工 I-33 以前是 `allow = false`、测试以人的身份经 `session.respond` 代判官开），O-37 加：没配判官，引用她的判不了照回，会和测试开的撞上）：终端管理员回复别人的一条叫她撤，NapCat 收到 `delete_msg`、编号照引用的原样；群名片写成「终端管理员」的普通成员叫她撤别人的回 `not-allowed`、不撤；撤她自己的谁叫都行；没引用的回 `no-quote`；NapCat 回失败的照原话（截到 200 个字符）回 `failed`。禁言：引用和 @ 是同一个人的禁他，`set_group_ban` 的秒数照给的，结果写 `10m`；0 秒解禁、结果写解禁；冒充的不能叫；@ 了两个人的、引用她自己的消息的、只 @ 了她的、秒数出了范围的各回那一句；30 天写 `30d`；群主（说的话没带身份，禁以前问 NapCat）、QQ 的管理员（照他说的话带的 `sender.role`，不再问）、白名单成员、终端管理员（引用他在这个群说过的话）、终端管理员的小号（对应表里有、没在这个群说过话，照 `venue.binding` 认）回 `protected`。戳一戳：@ 的那一个 `group_poke`，没 @ 的戳叫她的人，@ 了两个人的回 `many-targets`；戳成了这一轮就结束、不再请求（施工 I-278），`end` 写假的接着说（`lanes.rs` 的支线戳完接着取图）。私聊：引用的撤 `delete_msg`、戳一戳 `friend_poke` 戳对方，工具面有 `recall`、`poke`、没有 `mute`；群会话三件都有；本机的会话一件都没有。
- 平台工具做不做、对谁做（O-31，`src/core/route/platform/tests.rs`）：工具名、秒数（边界、负的、小数、字）怎么读；管理的人只照 `owner`、`by.role`，私聊的终端管理员照 `by.via`；撤回照引用，她的谁都撤、别人的要管理的人，桥不认识的当别人的；叫她做的那条和叫的人对不上的当没有；禁言去掉她、去重，引用一个 @ 另一个算两个，终端管理员、白名单成员动不得，解禁谁都解；先看谁叫的再看秒数；戳一戳 @ 一个的戳他、两个的不戳、没 @ 的戳叫的人（引用不算）；私聊撤回不分谁的、戳一戳只戳对方；每一种不做的对上那一句的名字；时长的写法。
- NapCat 没成算成哪一句（O-31，`src/core/route/acting/tests.rs`）：回了失败的照 `message`、空的换 `wording`、再空的写 `retcode`，去掉首尾空白、截到 200 个字符；等不到是 `unanswered`，断了是 `unreachable`。
- 叫她做的那条（O-31，`src/core/route/projection/origin_tests.rs`）：主线这一轮她回的那一条带引用和 @，并进来的换上，这一轮完了没有；引用她的、别人的、桥不认识的；终端管理员照他在这个群说过的话认。
- 群成员的身份（O-31，`members.rs`、`frames.rs`）：身份同名字一样记一阵、按群分开、不混进名字；`role` 只认 `owner`、`admin`、`member`；群消息的 `sender.role` 认进 `Posted`。
- 问到的「是不是终端管理员」（O-31，`src/core/route/bindings/tests.rs`）：记下的取得到，过了 `binding_seconds` 的要再问，不是的也记，再记一次照新的，0 是每次都问。
- 交给跟核心的那一头（O-31，`src/core/provider/tests.rs`、`provider.rs`）：三件（O-33 起四件，加 `fetch_media`）的 `tool.call` 读的一头原样交出去；登记的参数四件（O-33 起五件，`fetch_media` 是 `venue`、O-33 只给群，O-35 起私聊、群都给）、`access`（三件 `venue`、`skip_reply` 是 `read`）、`venues` 照表；进程里的桥在不认识的会话里答 `unreachable`；三件的说明、答的话写坏了的桥起不来。
- 这一轮不说话了（O-26，`src/core/route/quiet/tests.rs`）：回复里有 `skip_reply` 的调用块的，这一轮记下，同一轮以后的回复也算；别的回合、别的会话的不算；调别的工具的、只有字的不算；那一轮的 `turn.ended` 清掉，别的回合的不清；没有回合编号的不看。
- 核心发来的请求（O-26，`src/core/provider/tests.rs`）：`tool.call` 的回应带原样的编号、照工具答，`skip_reply` 的带 `end_turn: true`、不认识的不带（O-38）；没有这个方法的回 -32601；推送、回应原样交回；`tool.cancel` 不交回。`provide` 的参数（`src/core/provider/tests.rs`）：每件五格，`skip_reply` 的说明、参数照资源原样，`access` 是 `read`，`venues` 是私聊、群，不写 `timeout_ms`。
- 群里的支线（O-36，真核心拉起真桥、假 NapCat、她照台词说，`lanes.rs`；`support/group.rs` 的 `venue_session` 只认主线、`lane_sessions` 列支线）：主线回 A 压着、B @ 她：分叉一条支线（`forked` 写着主线、`seal_after` 是 1），支线第一次请求和主线这一轮的请求 system、工具面一样、前面的消息逐字节一样，最后一条带一块 `another-line`、写它回的 B 那一条，主线那一次写 A 那一条（I-21）；A 再催并进主线（`turn.joined`），B 再催抄进支线（`cause` 是原编号加 `/branch`、`ambient` 真、`by` 是 B）并进支线，C 叫她支线满了并进主线；主线、支线的话各引用各在回的那一条，`venue.delivered` 都记在主线、`line` 是那条线、`turn` 是那条线的回合编号，支线的日志里没有；支线跑完封存。主线闲了、支线还在回 B，C 开主线，那一块写 C 那一条；支线封存以后 B 再叫她开主线，那一次的近况里有支线说的话（`[you]`）、那一块只写他这一条，没有再分叉。规则的顶替窗口 1 秒、再催的过了窗口才发（窗口里的是打断重来，I-21）。支线里调 `poke` 戳的是 B 那一条 @ 的人，`fetch_media` 找得到发到哪（答 `not-found`，不是 `unreachable`）。支线开的回合算进限流：`2/1h` 的群一条主线、一条支线以后 C 叫她记 `notice`、`rate_limited`。改之前四个都是红的（等不到支线的那一次请求、等不到戳一戳）。
- 支线的投影（O-36，`src/core/route/projection/lanes_tests.rs`）：刚分叉的回的是分派给它的人、带的事实指它，主线带的指主线在回的；分叉点以内的不抄、以后的照抄的写法（字、`as` 带 `role`、`venue` 加 `ambient`、图写进 `attachments`），抄过的不再抄、`respond` 的 `to` 照对照表换；支线开的回合换回主线序号、算进 `turns`，她在支线说的照主线序号认她回的那一条；重的、别的支线的不收；完了还占着位置、封存了去掉；接着开的一轮照支线自己并进来的找回；回合编号撞上时这一轮入队了的、她的最后一段、判过要回的各认各的线；人话只留到用不着为止。
- 回放校准（O-37，真核心拉起真桥、假 NapCat、她照剧本说、判官那一次发到本机回环上的假服务器，`tests/replayed.rs`）：别人 @ 她、判官两次都读不出，开一轮、她的话发回群里，判断里 `unjudged: unreadable`、没有 `score`、`outcome: reply`；她刚说过话、有人接一句、判官判不了，只记下，不另开回合；她说完 30 秒里，只发一张图、只发一个合并转发（取不到，正文只有占位）的条件是空的、只记下、判官一次都没问到，同一个窗口里有字的一句照旧刚说过话、问判官，近况里图照记、占位照写。没有字（`tests/segments.rs`）：只有图、只有转发、只有卡片、空白夹着占位和图、只有小黄脸、空的 CQ 码、空的段数组算；带一个字、字里写着 `[forward]` 还有别的、@ 了别人带图、有字的 CQ 码不算。出厂的续聊窗口（`src/core/route/decide/tests.rs`）：她回了小林 20 秒、29 秒以后小林接着说算续聊，正好 30 秒以前的不算。

**施工时定的**（O-8）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 1 | 只要两项配置：端口、令牌；机器人的号照 NapCat 报的 | 握手时 NapCat 自己报，现在用不上第三项 | 先声明 `onebot.self_id` |
| 2 | 默认端口 8301 | 网页软件是 8300，挨着好记；旧版 QQ 和网页共用 8300，NapCat 的端口要跟着网页变（18 第三节） | 和网页共用 |
| 3 | NapCat 必须带令牌；没设时桥照样起来，NapCat 的端口照开、连进来一律 401，设了不用重启（O-16 补，2026-10-07；补二，2026-10-08 项目主人定）。**O-28 下改**：令牌在网页「软件后台」里接入通讯平台 的页面上生成（「后台页」） | 18 第三节「默认只接本机，并且要带访问令牌」「还没配好就 `start`」：第一次用在页面上生成令牌，不用先上命令行；端口先开着，令牌一设 NapCat 下一次连就通（O-20 起推来了就换） | 本机连进来的可以不带；令牌没设就不起来（O-8 原来的做法：WebUI 也打不开，和 18 第三节对不上）；令牌没设不开 NapCat 的端口（O-16 补的做法：设了要重启才开） |
| 4 | 订阅不写 `after` | 桥重启不重发旧回复；桥停着时她说的也不补发（O-25 中，「出站队列」第 6 条：可能已经发出去了） | 记住看到哪条、重启接着推 |
| 5 | 核心断了桥就退（O-18 做了：标准输入读到头就停，崩了由核心退避重启，第 21 条） | 9-4 以后核心拉起，崩了照退避重起；桥里不另写一套重连 | 桥自己重连核心 |
| 6 | **已去掉（O-20，2026-10-09）**：桥不读系统配置和密钥文件，用核心交的：握手回应的 `config`、推送 `extension.config`（`extensions.md`「配置」，核心那一头 9-4 下下），只在核心亲手拉起、走标准输入输出的连接上给，密钥是真值（`config.md` 第九条的例外）；不再依赖 `miyu-core`、`miyu-endpoint`（18 第一节「不依赖核心的 crate」）。原来（O-8 到 O-19）是权宜：桥用核心那一份读配置的代码（`Config::load`，照核心登记的全部清单）自己读，只读，令牌对不上时重读（O-16 补二）；系统配置里写了软件包的键时 `im.log` 记一条不认识的键的 `WARN`，随它一起没了 | 密钥不经头的协议交出去，桥要用令牌的值；握手正好在开监听以前，回应里带上配置，起来时就有 | 经 `config.get` 读：拿不到密钥的值；桥自己读盘（原来的权宜） |
| 7 | 两项放在高级页的「QQ 桥」组（`onebot`），排在「运行日志」后面 | 页的先后不变；一个桥一组，以后的几项跟着进来 | 放进权限页「平台账号」组：端口不是权限 |
| 8 | 会话不在了：`session_not_found`、`session_stopped` 都忘掉、再问一次 `venue.session`、再发一次，只重来一次；推来 `resync` 的再订阅一次（不写 `after`） | 会话被删、停了都是这个场所以后还要说话；只重来一次不会打转 | 只认 `session_not_found`：会话停了以后这个私聊就一直发不进去 |
| 9 | 发进去的字照原样；去掉首尾空白是空的才不送 | `session.send` 照原样成一块文字 | 先去掉首尾空白再发 |
| 10 | 回话照她说的先后放进写队列，等 NapCat 回应的那一步交给别的任务 | 一句话的回应要等，几句话的先后不能乱 | 每句回话一个任务从头发：先后靠调度 |
| 11 | 查询参数里的令牌照原样比，不做百分号解码 | NapCat 用头出示；朴素 | 照 URL 解码 |
| 12 | 自己编的命令编号（`venue.session`、`subscribe`）带一段随机前缀 | 同一个编号核心交回上一次的结果，桥重启以后从 1 数起会撞上 | 从 1 数起 |
| 13 | 握手报 `head.kind = "im"`、`caps.input = false` | 场所会话没人能确认（`venues.md`） | 照终端报能输入 |
| 14 | 跟核心的那一头崩了、发回话的任务崩了（是 bug）：说一句带原话、退出码 1 | 桥这时已经不能干活（发回话的任务只等回应、记日志，它崩了说明那一头的代码有错），照实报，不装作还在跑 | 记一行接着跑；当成核心断了退（原因说错了，排查走错路） |
| 15 | 桥自己的数（路径、调用时限、两个队列、接不了连接歇多久）放在 `im/data/bridge.json`，照 `web.json` 读；登记簿门禁只豁免这一份文件 | 数是数据，住在代码之外；不进配置清单：没有人要改它们，进了清单就要给人看的名字、说明和设置页的位置。只豁免一份文件：这个包以后要放给模型看的字（群聊），整个包豁免会漏查 | 写成代码里的常量；进 `onebot.*` 配置；照 mermaid、net 豁免整个 `im/data/` |
| 16 | 平台的名字 `qq` 只写一处（`onebot.rs` 的 `PLATFORM`），场所、平台上的人、命令编号都经三个小函数拼（前两个经群聊内核拼，第 20 条） | 散在几处，改一处漏一处，拼出来的场所和找会话用的对不上 | 每处自己 `format!` |
| 17 | 给人看的字放 `im/data/human/{zh,en,ja}.json`，照核心的格式和 `Human::load` 读；`ja.json` 照英文写（O-45 改成日文，2026-10-17 项目主人定）；找不到资源目录、字读不懂时印原话 | 文字是数据；照核心的格式，门禁（`human_languages.rs`）一起查三种语言的键、字段对得上；日文没有专门写的，和核心拒绝时的话一样照英文。资源目录、字本身出问题时没有字可用，只能印原话 | 留在 `texts.rs` 里；不写 `ja.json` 让 `Human::load` 退到英文（门禁要求三份都在） |
| 18 | 握手的回应没带 `language`：照连不上核心退，退出码 1 | `protocol.md`「握手」说回应一定带；没带是协议不对，照实说 | 当成英文接着跑 |
| 19 | 算出来的 `Sec-WebSocket-Accept` 放不进头：回 400、不升级 | 回 101 却不带它，NapCat 握手失败，这一头却当升级成了 | 照样回 101 |
| 20 | 场所、平台上的人经群聊内核拼（`Venue::new`、`miyu_chat::person`），拼不出来的记一行 `WARN`、这条不送；命令编号末尾加事件的 `time`，没带、读不出的照 `0` 拼（照 `chat.md` 第七条第 1 条改，2026-10-07） | 编号的规矩只有一份，桥拼的和群聊内核解的对得上。加时刻：NapCat 重置本地库以后消息编号会重号，只拼编号的话新消息被当成重发吞掉（O 线自查第 17 条）。没带 `time` 照 `0`：OneBot v11 每个事件都带 `time`，没带是实现不合规；照 `0` 拼消息照样送，去重退回只看消息编号，和加时刻以前一样，不比不收差 | 没带的不收：终端管理员的话被吞了还看不出来；照桥收到时的本机时刻拼：同一条重发过来时刻不同，去重失效 |

**施工时定的**（O-18，2026-10-08；表头的五条照施工单的推荐定：`serve` 只说标准输入输出、`status` 读状态文件、开关调 `extension.*`、`logs` 两份都印、测试照核心的办法）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 21 | 标准输入读到头、标准输出写不进：好好停下，退出码 0，不说话，运行日志一行 | 读到头是核心请它退出（`extensions.md`「怎么走」第 4 条），不是出错；核心停它时不看退出码，核心自己没了也没人看。说话会进 `onebot.stderr`，每停一次多一句 | 照原来的「核心断了」说一句、退出码 1 |
| 22 | 握手等回应有期限 `hello_seconds`（出厂 10 秒，放 `bridge.json`），等不到说 `failure/not-spawned`（`serve` 只由核心拉起、用 `miyu im start`），退出码 1 | 从终端跑起来的人看得懂该怎么做，不是对着一行 JSON 干等；核心的握手当场就回，10 秒等不到就是没有核心 | 一直等到标准输入读到头；照 `call_timeout_seconds`（那是等 NapCat 的数） |
| 23 | 状态文件在 im 的状态目录里（I-121 起照核心给的环境变量，没给的照核心的门面算），带桥的进程号；`status` 只在 `extension.status` 说在跑、进程号对得上时用它；变了才写，先写临时文件再改名；桥退出不删 | 核心给的工作目录就是这里，照数据根算的和它一样，在进程里跑的测试也不会写进源码树；进程号对得上，才不会把上一个进程留下的当成这一个的（刚拉起、还没写的那一下）；不删：崩了的删不了，删不删都靠进程号判 | 照工作目录写相对路径；不带进程号、照文件的时刻判 |
| 24 | `start`、`stop`、`restart`、`status` 照终端的样子连核心（`miyu_webserve::open::Core`，原来和 `miyu-im web` 同一个）：没在跑就拉起 | 开关在核心那边，核心不在开不了也关不了；`status` 拉起核心时照开关拉起桥，和核心下一次起来一样 | 核心没在跑就说没在跑、什么都不做 |
| 25 | `start`、`restart` 说一句再照回应说它这时的样子（多半是「正在起来」），不等它握手 | 施工单「照回应说一句」；要看起来没有，`status` 一问就知道；等它握手要再定等多久 | 等到在跑或者停下再说 |
| 26 | `logs`：标准错误那一份有内容的先印，再印运行日志，两段各带一行标题；只有运行日志的不带标题、原样印；整份印、不截；`-f` 接着跟运行日志，文件变短了从头读 | `-f` 新写的行接在最后一段后面，看的人不会以为是标准错误；截多少由 `tail`、管道定 | 先印运行日志、再印标准错误；只印最后几行 |
| 27 | `-h`、`--help` 印用法到标准输出、退出码 0；用法改成 `miyu im …` 的写法，`serve` 只在括号里提一句 | `miyu help onebot` 转成 `--help`（9-2），帮助由包自己说；人敲的是 `miyu im …` | 照用法不对报退出码 2 |
| 28 | 测试：真核心（测试程序里的 `Core`）照出厂的清单拉起真的 `miyu-im`：程序硬链接到测试程序旁边（不拷：拷的时候开着写的句柄，同一个测试程序里别的测试这时起的子进程会带着它，接着拉起时 Linux 回 `ETXTBSY`）；在进程里跑的桥用内存里的管道，测试那一头把握手补上本机令牌、经本机套接字交给核心 | 和核心测扩展的办法一样，三个平台都成立；出厂的清单也跟着测到；核心「不看凭据」的入口不为测试公开，桥自己的代码不带凭据，由真进程的测试守着 | 测试里自己拉起、接管道；公开 `serve_spawned` |
| 29 | 核心拉起扩展时把 `MIYU_HOME`、`MIYU_RESOURCES` 设成核心正在用的数据根、资源目录（核心那边改，`extensions.md`「怎么走」第 1 条） | 测试里的核心跑在测试程序里，环境里没有临时的数据根，拉起的桥会去碰真的数据、也找不到资源目录；正式跑时也保证扩展和核心认同一份 | 测试里另起一个核心程序；测试程序带着环境变量把自己再跑一遍 |

**施工时定的**（O-19，2026-10-08；施工单「要定的」三条照推荐定：认不出的当普通的话交给她、命令和发消息同一个编号拼法、被拒的不交给她）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 30 | 斜杠命令写成第 7、8 条之间不占编号的一段（「斜杠命令」） | 后面第 8 到 12 条的编号在这一页别的地方、代码注释里引用着，插一条要跟着改一片，和这一步无关 | 插成第 8 条、后面的往后挪 |
| 31 | 被拒的那一句用核心拒绝的回应里的 `error.message`，桥的 `human/*.json` 不另配 | 核心拒绝的回应本来就照这个连接的语言写好（`protocol.md`「出错」：`message` 照握手时的语言），终端、网页说的也是这一句；桥另配一份，两边说法会不一样，核心加原因码桥还要跟着加 | 照原因码在 `human/*.json` 里配一句 |
| 32 | 认 `/` 照核心的认法：去掉开头的 Unicode 空白看头一个字；交过去的 `text` 照原样，命令名由核心认 | 桥只分「像不像命令」，认得哪些、别名、谁能用都在核心（`04-核心协议.md` P4）；加命令不用改桥 | 桥自己列一份命令名，只交认得的 |
| 33 | 只有 `unknown_command` 当普通的话；`bad_params` 照被拒发回核心那一句 | 施工单以为 `/` 后面是空白回 `bad_params`，核心其实回 `unknown_command`（`command.run` 第 1 条，核心的测试 `/ clear` 也是），施工单要的「`/ 你好` 照普通的话」照样成立。桥只交 `/` 开头的，核心对它回 `bad_params` 只剩一种：命令认出来了、后面的字不对（例如有记忆的会话里空的 `/remember`），这是给人的命令，该把「参数不对」告诉人，不该当话交给她。现在场所会话碰不到它，为它另写一个分支也测不到（施工时手写的变异照着这个分支改，没有测试逮得住） | 照施工单把 `bad_params` 也当普通的话 |
| 34 | 同一条命令重发：核心回的和头一次一样，回执照样再发一次 | 桥从回应分不出是不是重发；要分得记住发过的编号，多一份状态、桥重启又忘了；平台重发少见，多一句回执不碍事，命令本身只执行一次 | 桥记住发过的编号，重发的不回 |
| 35 | 回执、被拒的那一句和她的回话走同一条路（同一个机器人号的写队列），运行日志同样记 `reply sent`；成了、被拒记 `INFO`，不是命令记 `DEBUG` | 先后不乱：回执不会跑到她前一句回话前面；被拒（例如没东西可清）是人看得到的正常结果，不是桥的毛病 | 回执另开一条路发；被拒记 `WARN` |
| 36 | 交过核心、有了会话（成了、被拒、交了话都算）就记下这个会话的回话发给谁 | 回执、被拒的那一句要发回去；原来只在交了话以后记，第一条就是命令的私聊没处发 | 只在交了话以后记 |

**施工时定的**（测试的偶发红，2026-10-08，主会话派的，和 O-19 分开提交）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 37 | 真的程序起桥的测试（`spawned.rs`、`stdio.rs`、`no_token.rs`、`commands.rs` 记运行日志那一个）照 `support/ports.rs` 的 `on_free_port` 跑：桥退出、标准错误说的正是挑的那个端口被占了，作废、换一个从头再来，最多 5 次；别的原因退出照旧当失败。等桥起来看状态文件在、里头的进程号是核心说的那个（端口绑上才写），不看端口连不连得上；换桥时怎么认是新的，见第 235 条。推来的新端口被别人先拿走了的（运行日志 `apply port in use port=<它>`），换一个再来（O-28 下：原来两个端口、`/apply`、`open.rs` 的几样随桥自己的网页去掉） | `free_port` 挑来马上放掉，过一阵真的程序才去绑；负载高时这个号被别的测试先拿走（进程里的桥照端口 0 让系统挑），桥说端口被占、退出码 1，测试偶发红。同时跑 6 份测试程序复现过（18 份里红 3 份，都是端口被占）。看端口连不连得上会把别人听着的当成桥 | 挑端口改成固定的号段：几份测试程序、别的会话同时跑照样撞；桥绑端口 0、测试读状态文件拿端口：`spawned.rs` 要测配置里写的端口 |

**施工时定的**（O-20，2026-10-09；施工单「要定的」三条照推荐定：握手回应里没有端口的照清单的默认值、`/apply` 施工时看（留着）、端口当场生效）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 38 | 握手回应里没有端口的（`null`、不是 0 到 65535 的整数的也算）照清单 `[settings]` 的默认值：起来时读资源目录里自己的清单（`miyu_store::packages` 出厂那一层的 `onebot`，`miyu_config::package` 读成样子），读不出来的起不来 | 核心交的是最终值，正常一定有；真没有就照默认值，不另起一套数，清单是唯一的那一份 | 起不来；在 `bridge.json` 里另写一份默认值 |
| 39 | `/apply` 留着，改成「照桥手里最新的配置换端口」：推送来了桥已经照它换了的，`/apply` 再照一次什么都不换，回实际听的两个端口；推送来时新端口被占、没换成的，`/apply` 再试一次，还被占回 409 和是哪个。**O-28 下改**：`/apply` 随桥自己的网页去掉；推来时被占、没换成的不再另试（第 167 条） | 页面存了端口要等换完的结果：WebUI 的端口换了要跳到新地址、被占了要说是哪个；只看 `/status`，页面得自己猜什么时候换完，页面这一步不改（核心的 `resources/software/onebot/web/` 不动）。页面的 `config.set` 回来以前，核心已经换上新的一份配置、叫醒了推送；回应还要经页面、浏览器再回到桥，推送先到。WebUI 的端口被推送换掉以后，页面这一次 `/apply` 走旧地址，回 403（Host 照新端口核对）或者连不上：页面照刚存的端口跳（原来第二条「施工时定的」第 37 条，无头浏览器里试出来的） | 去掉 `/apply`，页面照 `/status` 看换没换完（页面要改，还要猜等多久） |
| 40 | 两个端口的生效时机改成 `now`：推送来了当场换，照 `/apply` 的办法（O-28 下：只剩 NapCat 的端口，办法挪进 `running/rebind.rs`） | 桥收得到推送，不用再说「下次启动时」；命令行改的也当场换 | 照旧 `head_start` |
| 41 | `/status` 的 `token` 只剩 `set`、`none`：没写引用、引用取不到，核心都不交（`extensions.md`「配置」第 2 条），桥分不出（后台页的 `status` 同此） | 照核心交的说，不另要；页面原来照 `missing` 说「引用的取不到」，现在两种都说「没设」，`missing` 那一支和 `web/token/missing` 一起删掉（页面照 `config.get` 里写没写引用分得出，要分的时候再加） | 请核心把取不到的另交一个记号（核心的形状要改） |
| 42 | 握手以前不读配置、不说话：起不来的照系统的语言说一句；运行日志装不上的那一句等握手回了语言再说；握手回了语言就照它说，端口被占那一句也是（`run` 多一个参数：握手回了语言叫一声） | 核心拉起的桥，握手以前没有配置可读；O-19 时发现端口被占那一句照的是握手以前的语言（`main.rs` 只在「听上了」那一刻换） | 只在「听上了」那一刻换（原来的做法）；端口被占那一句自己带上语言 |
| 43 | `miyu-im web` 照状态文件的 `web` 找桥的网页，没有状态文件的照清单的默认值；`open/not-running` 去掉「改过 im.web 的，miyu im restart」。**O-28 下**：`miyu-im web` 去掉，这一条作废 | 桥不再自己读配置；状态文件写的是桥实际听的端口（推送、`/apply` 换过的照换过的），比配置里写的准（新端口被占、没换成的，配置里是新的、桥还在旧的上）；端口改了当场换，不用 `restart` | 经核心的 `config.get` 问 `im.web`（要先连核心，桥没在跑也拉起核心；被占没换成时问到的不对） |
| 44 | `start`、`stop`、`restart`、`status`、`logs` 握手以前照系统的语言，不再读 `ui.language`；系统的语言照 `zh`、`ja` 开头的认，别的英文，和核心照 `locale` 算的一样，写在 `texts.rs` | 桥不读配置；`start` 这几样握手以后照核心回的语言说（照旧），握手以前只有连不上核心那一句；`logs` 只说标题和「还没有」那一句 | 经核心问语言（`logs` 不连核心） |
| 45 | 推来的 `extension.config` 由跟核心的那一头（`core/route.rs`）交给 `serve.rs`：令牌当场换上；两个端口变了另起一个任务照 `/apply` 的办法换（O-28 下：只剩 NapCat 的端口，`running/rebind.rs` 的 `latest`） | 拿着跟核心的连接的只有那一个任务，它够不着监听；换端口和 `/apply` 原来是同一段代码（`web/apply.rs` 的 `latest`），同时来的几次锁着一个一个办，每次照这时手里最新的 | 跟核心的那一头自己换端口 |
| 46 | 两个端口的说明去掉「在 QQ 桥的网页上改、保存的，当场生效」，别的照核心那一份原样搬 | 生效时机改成 `now`，参考文件自己写「立即生效」；只说网页上的，像是命令行改的不当场生效 | 一字不改地搬过来 |
| 47 | 测试：测试里的核心照出厂的清单拼进包的配置项（`miyu-core` 的 `Packaged`，和真核心起来时一样；`miyu-core` 挪进开发依赖）；进程里跑的桥，测试那一头的转接在握手的回应里填 `config`，要改配置的照推送的样子写 `extension.config`；真核心拉起真桥的测试守着核心真的交、真的推 | 握手交配置、推送只给核心亲手拉起的连接，进程里跑的桥连的是本机套接字，核心不给；转接照样子填，桥的代码走的是同一条路 | 核心为测试公开「当成亲手拉起的」入口 |
| 48 | 依赖照 `cargo metadata` 查（测试 `dependencies.rs`） | 施工单验收第 1 条；分层门禁只管层，第 5 层依赖第 4 层是允许的，和门禁读同一份 | 改分层门禁（全仓的规则，不为一个包加） |

**施工时定的**（桥：陌生人的私聊照旧不接，2026-10-09 和核心的主会话定）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 49 | `venue.session` 回应带 `account`、等于桥自己的账号（握手回应的 `account`）的私聊是陌生人：照 `no_system_account` 不接，同一个人只记一行，会话编号不记进缓存、不订阅；没带 `account` 的照常接（第 7 条） | 核心 O-4 中（系统账号）以后，陌生人在 `venue.session` 不再被拒，照常造会话（属主是系统账号 `onebot`）；进站链要到接群那一步才接进桥，这期间私聊不能敞开，只接终端管理员。核心等桥这一处进了 main 再合 O-4 中；没带 `account` 的照现在办，桥这一处不依赖核心先做 | 等接群那一步再管（这期间陌生人的话直接交给她）；记进缓存（下一条不再问，陌生人后来成了终端管理员也认不出） |

**施工时定的**（O-21，2026-10-09；施工单「要定的」三条照推荐定：用的时候看一眼修改时刻、系统的写错了只丢坏的、系统的违规词表放 `system/modules/onebot/`）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 50 | 系统那一份读不成的（超过 1 MiB、不是 UTF-8、读不了）照空的用：规则文件照样替换同名的出厂那一份、自己没有规则；违规词表照空的；问题照样报 | 替换看的是同名的文件在不在，和群聊内核对 TOML 写法不对的办法一样（整份不用，出厂那份也不读）；配置起来时读不好的也照空的（`config.md` 的 `using-nothing`） | 读不成的当没有（出厂那份顶上来：同一个文件写法不对和读不成结果不一样）；照上一次读好的用（要一份一份记着，重读又是整份的） |
| 51 | 规则文件：`venues.d/` 里名字以 `.toml` 结尾、不以 `.` 开头的普通文件（跟着链接）；名字不是 UTF-8 的不认 | 编辑器的锁文件（`.#80-x.toml`）、隐藏文件不当规则；名字要按字节排、要印出来 | 收所有 `.toml` |
| 52 | 出厂的起来时读一次、单独查一次，放在内存里，跑着不再读、不看变没变；有问题握手以前说 `failure/factory` 和每一条问题、退出码 1 | 出厂的随包装好，跑着不会变（换包要重启桥）；系统同名替换以后出厂那份不读，单独查才查得全；和 `bridge.json` 一样是资源，握手以前读 | 出厂的也看修改时刻；出厂的问题只说一句「起不来」带第一条 |
| 53 | 变没变照文件列表、每一份的修改时刻和大小比（`venues.d/` 列不出的记目录本身）；隔多久看一次是 `bridge.json` 的 `rules_check_millis`（出厂 1000）；用的一方交进当时的时刻 | 大小顺手一起比，修改时刻粗的文件系统上同一秒里改了多半也看得出；数是数据；交进时刻，测试不用等一秒 | 只比修改时刻；写死 1 秒；里面自己取钟 |
| 54 | 起来时（握手以后）读一次系统的、问题记运行日志；桥里还没有别处用它 | 施工单要「桥把它们读进来」，写错的规则起来就看得见；用到它们的进站链、主动回复判断、出站随接群的几步 | 等用到的那一步再读 |
| 55 | `venue show`：只印规则设到的项，照键排，值照 TOML 写，接一句没列出的参数照 `defaults.toml`；问题印在标准输出上、在后面；有问题也是退出码 0；场所编号认不出退出码 2（用法不对）；出厂的有问题照起来时那样说、退出码 1；违规词表不印 | `Params` 交的是换算好的格（毫秒、字符），印不回原文；`Resolved` 照键排好了；问题是看的内容的一部分，像 `udevadm info`；出厂的有问题桥起不来，套出来的也不对；词表不分场所 | 参数三十几项都印；问题印在标准错误上、有问题退出码 1 |
| 56 | 问题说成话：在哪（出厂或系统、文件、第几条规则、第几行）加错在哪，一种原因码一句（`problem/…`），出厂参数缺了的另一句；不照配置的 `tell` 说 | `tell` 要配置清单的项才说得出期望什么，规则的属性、参数的声明不在配置清单里（群聊内核里是私有的）；原文 `got` 已经够人看出错在哪 | 照 `tell` 说（要群聊内核交出每一项的类型）；只印原因码 |

**施工时定的**（O-22，2026-10-09；施工单「要定的」三条照推荐定：QQ 的群主、管理员不算 `manager`，@ 的名字照群成员的缓存、拿不到写号，合并转发、卡片写占位）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 57 | 群消息、撤回写成第 12 条后面不占编号的两段（「群消息」「撤回」） | 同第 30 条：第 8 到 12 条的编号在这一页别处、代码注释里引用着 | 插成编号的几条 |
| 58 | `role` 只照场所规则的 `managers`；QQ 的群主、管理员不自动算 `manager` | `manager` 在核心里管的是谁能用 `/clear` 这类命令；群管理员能清她的上下文不对（施工单「要定的」第 1 条） | 群主、管理员自动算 |
| 59 | @ 的名字照群成员的缓存：每条群消息的发的人顺手记下，缺了的问 `get_group_member_info`（`no_cache: false`），记 `member_names_seconds`（出厂 600 秒，照旧版）；一条里调不成一次，后面的不再调、写号 | NapCat 的 `at` 段只有 `qq`（查过 NapCat 4.x 的代码，带名字那一行注释掉了），名字得另取；发过言的人最常被 @，顺手记下省一次调用；跟核心的那一头一条条照先后办，NapCat 一卡，一条 @ 十个人就要等十个时限 | 一律写号（施工单「要定的」第 2 条没选）；一律问 NapCat、不记 |
| 60 | @全体成员正文里不写，只记 `mentions_all` | 核心照这一格在 @ 那一行写 `@all`；正文里写就要一句「@全体成员」的字，又是一份要配语言的字，她也会看到两遍 | 正文里写 `@全体成员` |
| 61 | 合并转发、卡片的占位是 `[forward]`、`[card]`，照核心渲染带的东西的写法 `[种类]` | 是一行里的格式记号，和核心写在代码里的 `[image]`、`[msg=…]` 一样，不是说明的话，不进登记簿（`docs/ledger.md`）；她看得出这里有一样东西、是什么种类（施工单「要定的」第 3 条） | 写中文的「[合并转发]」；整段不记 |
| 62 | CQ 字符串只读字（第 6 条的办法），@、引用、带的东西不认 | 施工单「字符串格式照现在私聊的办法也认」；NapCat 照这一页配成数组格式，字符串格式只是兜底 | 把 CQ 码也拆成段 |
| 63 | 场所的格照核心的写法洗：名字去掉控制字符、截到 64（带的东西的名字 200）个字符，空白的不写；引用、带的东西的编号不合（空的、超过 128 个字符、有控制字符）的那一格、那一样不记，消息照记 | 核心收到写错的格整条 `bad_params`、什么都不记（`venues.md`「场所的格」）：一个怪名字、一个长编号不能让整条消息丢了 | 原样交，让核心拒 |
| 64 | 群会话不订阅（O-23 改：从头订阅，第 71 条）；斜杠命令的回执、被拒的那一句直接经 `send_group_msg` 发回群 | 这一步群里只记旁听、不开回合，没有她的回话要发；她在群里说话随出站链（O-24），到时候再订阅 | 订阅了把她的回话直接发进群（绕过出站链） |
| 65 | `asleep` 照群聊内核的回合闸问：`gate()` 只交睡眠，闸说推迟就是睡着；此刻照桥的钟，时区照本机此刻的偏移（`jiff`，和核心造会话时钉下时区的办法一样） | 内核的 `Sleep` 只能从原文读，格不公开，判睡没睡的那一处在闸里；不为这一步改群聊内核。桥和核心在同一台机器上，核心钉下的时区就是这台机器的；`jiff` 本来就在依赖图里（`miyu-log` 用它） | 桥自己算一天里的第几分钟（第二份算法）；照事件的 `time` 算（可能没带、是 0） |
| 66 | 规则写错（人格、预设不存在、预设写错）：同一个群只记一行运行日志，桥起来以后只记一次，和私聊的陌生人同一张「记过的」（键从号换成场所编号） | 一个群每条消息记一行，日志会被刷满；改好以后消息照记，看得出来 | 每条都记；改好又改坏了再记一行（要多记一份状态，换来的只是少见的一行日志） |
| 67 | 只有带的东西、没有字的群消息照样交 `text: ""`：O-22 时核心回 `empty_message`、记一行 `WARN`，核心 O-13 补以后收了，记成没有内容块的 `message.user`；私聊的照旧不送 | 核心的 `session.send` 字是空的就没有内容块，内核拒空的消息，不看 `venue.media`；只有图的群消息是最常见的消息之一，要核心改（2026-10-09 主会话定：转给核心的会话，核心改了桥不用改）。私聊每条都开回合，只有图的私聊交给她要先能看图（平台工具那一步） | 桥塞一个空格（内容块里留一个空格，是 hack）；桥写「[图片]」（和核心渲染的 `[image]` 重复） |
| 68 | 私聊带上场所的格，不写 `ambient`、`asleep`；`venue.session` 的人格、预设、工作区只给群交（O-27：白名单成员的私聊也交，第 146 条） | 私聊每一条都开回合；施工单只给群写了 `persona`、`preset`、`cwd`，终端管理员私聊的会话怎么造这一步不动 | 私聊也照规则交人格 |
| 69 | 机器人自己发的（`user_id` 等于 `self_id`）私聊、群消息都不看 | 她说过的话由出站记 `venue.delivered`（O-24）；NapCat 开了「上报自己发的消息」时会收到 | 只管群的 |
| 70 | 撤回的命令编号自己编（带随机前缀的那一种），撤的人照 `operator_id`；撤她自己的也记 | 平台不重发通知；谁撤的就是 `operator_id`，撤的是谁的由核心照 `msg` 找到那一条 | 照消息编号拼编号去重 |

**施工时定的**（O-23 上，2026-10-09；施工单「要定的」四条照推荐定：终端管理员照核心记下的 `by` 认、只有主线、当没被禁言、要问判官的两条路只记判断）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 71 | 群会话找到了就订阅、写 `after: 0`；补来的、推来的走同一条路收进投影，序号不大于回应的 `upto` 的她的话不发 | 投影都从日志来（施工单），协议有现成的补发，不另要取历史的办法，桥也不读核心的存储（`01-架构.md` 第五节第 1 条）；补来的不发，桥重启不重发旧的回复 | 读会话目录里的日志文件；`session.page` 按轮翻（旁听的消息不成轮） |
| 72 | 判以前先把这个会话留着没办的推送收进投影：`Core` 交出留着的这个会话的事件推送，别的照旧留着 | 发的人是不是终端管理员要看核心刚推来的那条 `message.user`；刚开的回合、刚记的提示、刚并进去的也都在里面，限流照这一刻的算。核心先推后回应，回应到了它们就在留着的里面 | 等主循环下一圈再判（判的时候投影还缺这一条）；另问核心这一条的 `by` |
| 73 | 白名单成员照 `im.trusted`（O-27 改名 `im.whitelist`）：握手交来的读一份放在跟核心的那一头，推来的换；字的列表，别的当空的，列表里不是字的不要 | 施工单「要定的」第 1 条只管终端管理员；`im.trusted` 是包的配置，握手交、推送换（O-20），和端口、令牌一样不读盘 | 桥自己读系统配置 |
| 74 | （O-36 作废，见第 223 条）不调 `dispatch`：开一轮、并进去、排队都是同一个 `session.respond`，核心照有没有在跑分 | 施工单「要定的」第 2 条：只有主线时三种结论桥做的是同一件事，调了不改结果，是用不到的代码 | 调了记进判断 |
| 75 | 不看 `discipline`、`parallel`：群一律照第三条的加值项和走路判（`discipline` 的那一半 O-23 下作废，第 87 条） | 这一步能回的只有终端管理员冲她来，各种规程结果一样；别的规程、支线随用到它们的步子 | 现在就分规程 |
| 76 | `ext.im.chat.decided` 的格是「群里怎么叫她」第 7 条那张表：判的几条、发的人是谁、进站链的结果和原因、旗、条件和加分、走的路、结论；名字照群聊内核的类型写成蛇形的字 | 施工单第 7 条要的几样，加进站链的结果：限流、睡着、提示也是判断；`standing` 是走路的输入，白名单成员是当时的配置，事后算不回来。判官的回答、算分的每一项、用的模型、耗时随 O-23 下加 | 只记结论 |
| 77 | 记判断、开一轮、记提示的命令编号是这条消息的命令编号加 `/decided`、`/respond`、`/queued`；`venue.delivered` 的自己编 | 核心照命令编号去重：同一条消息至多一次判断、一次开回合、一次提示，看日志的 `cause` 也认得出是哪一条消息的；发出去的话没有平台给的编号可拼 | 都自己编 |
| 78 | 重发的（`session.send` 回的序号在收留着的推送以前就在投影里）不再判 | 第 77 条只在编号一样时管用；投影变了以后再判结论会不一样（头一次只记下，第二次开了一轮），同一条消息只判一次 | 交给核心照编号去重 |
| 79 | 没有字：正文的每一段都是空白或者占位、没有 @，带没带东西、带的什么都算（O-37 改，原来是「只有表情：正文空白、带的东西都是表情」）；只有带的东西：正文空白、带了东西（图、文件、表情都算） | 照 `Facts` 两格的意思：没有字的不算刚说过话，只带了图、文件、语音也不是在接话（2026-10-11 项目主人看了回放定，照旧版；回放里这一类差了一千三百多条）；只有带的东西的不抽样（只有占位的照旧抽，第 222 条） | 只有表情算没有字（O-37 以前） |
| 80 | 限流的提示是 `human/*.json` 的 `group/rate-limited`，照握手回的语言说；那种语言的字读不懂的照系统的语言（`main.rs` 那一头也是照原来的说） | 给人看的字（施工单）；说话的人不是她，不用第一人称 | 写在代码里；写成她的口吻（人格侧的字） |
| 81 | NapCat 回的 `message_id` 当 `venue.delivered` 的 `msg`；回的里没有的不记，记一行 `WARN` | 核心照 `msg` 认「引用她」，`msg` 必写；编一个对不上平台的编号，引用她就认不出 | 自己编一个 |
| 82 | 掉了队照收到的最后一条再订阅，补来的照样收进投影，她的话不发 | 投影不缺；补来的回话不补发（O-25 中，「出站队列」第 6 条），桥连得好好的不会掉队（读的一头一直在读） | 从头再订阅；补来的照样发 |
| 83 | 投影不剪：每条人说的话记序号和发的人，每个回合、每轮回复、每个提示都记 | 都是从日志算得出的，桥重启重建；一条几十个字节，核心载入会话本来就整份读进内存；剪了以后很早的消息被当触发时认不出发的人 | 照时间窗剪（窗口是按场所改的参数，剪多了要再读） |
| 84 | 等 NapCat 回应的任务（回话、回执，私聊、群都算）的结果照放进写队列的先后交回来（`FuturesOrdered` 收着各个任务），`venue.delivered` 照发的先后记；任务的崩照旧交上去，放下跟核心的那一头时不掐它们（只等回应、记日志，连接断了、到了时限自己就完） | NapCat 并着办动作，回的先后不一定照发的先后；原来一个 `JoinSet`、谁先完先交，拆成两段的一句话 macOS、Windows 的 CI 上记反过（第二段先记），核心照日志的先后画她说的话，就画反了 | 一句话一个任务、里面几段照先后等（几句话之间照样会乱）；记的时候照编号重排（多一份状态） |

**施工时定的**（O-23 下，2026-10-09；施工单「要定的」三条照推荐定：放下在判的请求不真的取消、回来的回答丢掉，判官的全局并发和排队等多久放 `bridge.json`，违规时给她看的预检结论这一步不做）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 85 | 判官的说明算出厂数据：和场所规则、出厂参数、违规词表一起在 `Factory::load` 里读、查，写坏了是打包的错，桥起不来 | 施工单第 1 条；同 O-21 出厂数据的做法，有错一起报；`violations.txt` 写坏了不等到第一次问判官才发现 | 第一次问判官时读 |
| 86 | 跟核心的那一头加一个并着发的调用口（`Caller`）：同一条连接，问判官的任务各自发请求，回应照编号分（编号是跟核心的那一头的前缀加 `-side-` 和序号）；等不到了的（超时的、放下的）回应来了丢掉；读的一头停了，等着的都交回断开。核心原来在一条连接上一条条答 `model.call`，判官一次几十秒，这段时间桥的 `session.send` 都排在它后面；施工时报给主会话，核心改成在后台答（施工 8-20 补，2026-10-09，照 `link.preview` 那一路），一个连接上不设上限，全局 4 个照桥这边限 | 桥只有核心给的这一条连接，另开要本机令牌、身份就成了管理员；判官要并着问几个、不挡别的消息 | 桥另开连接；判官在跟核心的那一头里一条条等 |
| 87 | 线路规程照「群里怎么叫她」第 10 条那张表分开走，写在桥里（`discipline.rs`），不进群聊内核 | 施工单只改 `onebot.md`；四种里只有 `chatty` 用得上判官，别的只是留哪些条件、走哪条路；别的平台的桥要用时再挪进群聊内核 | 进群聊内核 |
| 88 | 没设 `discipline` 的群照 `chatty` | 出厂的群规则就是 `chatty`；O-23 上不看它时群一律照 `chatty` 判，没设的行为不变 | 照 `when-called`；报错 |
| 89 | `wake` 的「回复以后一小段时间内不用再叫」照续聊算（她刚回过的人、续聊的窗口），不照刚说过话（谁都算）；`wake` 不看顶替，`when-called` 看（18 第七节那张表只给 `when-called` 写了「同一个人接连发的几条」） | 叫醒她的是那个人；照刚说过话，热闹的群里她每说一句就给所有人开 30 秒的门，一句接一句停不下来 | 刚说过话 |
| 90 | 不是 `chatty` 的不抽样、不打分；`when-called`、`wake` 里只有违规旗的问判官只查违规，严重程度够了才回，和别的条件一起的照原来的走；`every-message` 不变，有字的照开一轮，违规旗只记进判断；都不带预检结论（2026-10-09 主会话审过以后改，原来是违规旗直接开一轮） | 18 第七节「违规审核」：关键词只能把判官拉起来，不能直接定违规（旧版 `OD` 一个词 7 天误报 447 次）；`every-message` 她回是因为每条都回，违规旗本来就没在定回不回，问了判官反而让带误报词的一句比普通的话更难被回；预检结论是给模型看的字，要实测、登记，另起一小步（施工单「要定的」第 3 条） | 违规旗直接开一轮；只记下；`every-message` 也问判官 |
| 91 | `Committed` 的口径是「判过要回、她还没回完」：从判断（回）记下起，到收了它的那一轮 `turn.ended` 为止，还没进哪一轮的照旧算 | 桥先记判断、紧接着 `session.respond`，核心当场记 `turn.started` 或 `turn.joined`；照「还没进哪一轮 `triggers`」，`Committed` 只存在一瞬，`Inherit` 走不到，「@ 她、3 秒后补一句没 @ 的」那一句她这一轮听不到（2026-10-09 主会话定，`chat.md` 第七条第 4 条同时改） | 照字面：还没进哪一轮 `triggers` |
| 92 | 几条一起判的，判官看的「这一条」是最后一条，前面几条在群聊记录里 | `venue.records` 只交一条的 `current`；前面几条就在它前面，判官看得到；要几条都当「这一条」得每条调一次再拼 | 每条调一次、拼起来 |
| 93 | `venue.records` 的 `count` 照 `judge.records` 原样交；群聊内核那一项的范围改成 1 到 100（`chat.md` 第八条，2026-10-09 主会话审过以后改，原来桥里把 0 照 1、超过 100 照 100 截） | 核心只收 1 到 100（`venues.md`「判官看的群聊记录」第 1 条）；范围对上了，参数写的就是判官看的，桥里不用另写一段截 | 参数照旧 0 到 1000、桥里截 |
| 94 | 重试：等不到、核心拒了（不分原因码）、读不出都再问；排队等不到、`venue.records` 被拒的不再问；记进判断的是最后一次的为什么 | 最朴素：判不了就再问，`retries` 出厂 1 次，多问一次花不了多少；排队等不到再排一次也一样，`venue.records` 被拒是这一条本身不对 | 照原因码挑着重试 |
| 95 | 放下的、等不到回答的判官请求，桥这边的任务照样等到回答（等不到的到时限）才放名额，回答丢掉 | 施工单「要定的」第 1 条；名额管的是同时在问模型的有几个，核心那边没取消，放了名额就多问了 | 放下就掐掉任务、放名额 |
| 96 | 耗时 `millis` 从交给判官（排队以前）算到有结果 | 排队也是在等判官；看日志的人要的是「这一条判了多久」 | 只算调 `model.call` 的 |
| 97 | `ext.im.chat.decided` 多四格：`discipline`、`supersede`、`judge`、`score`（「群里怎么叫她」第 7 条那张表）；`judge` 里不记判官回的原文 | 施工单第 7 条要的几样；读得出的已经拆成格，读不出的记为什么就够查，原文会撑大一条日志 | 记原文 |
| 98 | 额度满了：终端管理员、白名单成员冲她来照回（不过判官）。O-27 改（2026-10-10 项目主人定：白名单成员冲她来的不过判官）；原来白名单成员冲她来的只记下 | 18 第六节「超了的那段时间，线路规程不抽样、不调判官」：不过判官的本来就不调判官；白名单成员不受限流 | 白名单成员这段时间只记下（O-23 下的做法） |
| 99 | 判官在判的时候同一个人又说了一条、要顶替的：桥这边先拿掉在判的那一条，判断等新的一次判完才记，只记一笔（`msgs` 是几条，命令编号照最后一条拼） | 一条消息只判一次（第 8 条）；放下的那一次没有结论 | 放下的那一次也记一笔 |
| 100 | 算分的此刻是判官回来的那一刻；参数照交给判官时套的那一份 | 判官可能跑几十秒，冷静照她这时的近期发言量；参数中途改了，同一次判断照同一份 | 照交给判官的那一刻 |
| 101 | 核心为并进去的那几条接着开的一轮，`turn.started` 只有指向那条 `turn.joined` 的 `trigger`：投影照它找回 `triggers` 的发的人（2026-10-09 主会话审过以后加） | 那一轮回的就是并进去的人；不找回，`venue.delivered` 的 `to` 是空的，续聊认不出（真跑时看到的）。日志里本来就有，不用核心多记一格 | 要核心在那一轮另记 `triggers` |

**施工时定的**（O-23 补，2026-10-09；项目主人定：判官也带人格，给一个开关，默认开，经核心的主会话转达）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 102 | 人格照订阅回应的 `persona` 认；原文经 `persona.read {persona, prompt: "persona"}` 读现在文件里的那一份；`judge.persona` 关了的、无人格的不带、不读。量过：带样本人格 `engineer`（测试用的那一份，人设一句），判官请求多 15 个 token（`persona-open`、人设那一句、`persona-close` 接起来，2026-10-09 在开发端点的 `deepseek-v4.1-flash` 上量，两次一样）；真人格照它人设的长度多（旧版 Miyu 的人设 1403 个，`26-提示词.md` 第五节） | 施工单第 1、2 条：订阅回应就是会话实际用的人格，场所规则没写的照核心的默认人格，桥自己算不出；`persona.read` 是核心现成的。不加给模型看的字：标签 O-11 就登记了，人格原文是人格自己的 | 照场所规则的 `persona`；照会话快照里冻着的（要核心另开口） |
| 103 | 读到的原文记 60 秒（`bridge.json` 的 `judge_persona_seconds`），几个问判官的任务共用一份；读不到的不记 | 施工单第 4 条：同一个人格一分钟里读一次就够，热闹的群一分钟里能问判官好几次；人格改了最多晚一分钟。照群成员名字的缓存放 `bridge.json`（第 59 条）：是桥这个进程的，不按场所改。读不到的不记：人格恢复了下一次就带上；日志一次一行，判官的次数有限流、名额压着 | 不记、每次读；记到桥重启；读不到的也记一阵 |
| 104 | 读人格在问判官的任务里，拿到群聊记录以后 | 跟核心的那一头不等它（同第 86 条）；记录被拒的不用读 | 交给判官以前在跟核心的那一头读 |

**施工时定的**（测试工具：同时链桥的程序，2026-10-09，O-25 上顺手修，和 O-25 上分开提交）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 105 | 测试程序旁边链 `miyu-im`（第 28 条）：已经是同一个文件的不动；不是的先链到旁边一个只有这一次用的名字，再改名盖上；链、改名的结果都不看，最后是同一个文件就成了，不是的才失败 | 几份测试程序并着跑时同时去链：原来先删再链，后到的撞 `File exists`，或者把别人刚链好的删掉、那一刻没有这个文件，测试红（O-23 下撞过）。改名是原子的，那个名字一直在，谁最后盖上的都是同一个文件 | 加锁文件排队链；先删再链、撞了当成功（八个线程一起链，几十轮里还会删掉别人刚链好的） |

**施工时定的**（O-25 上，2026-10-09；施工单「要定的」三条照推荐定：一轮几条触发的引用最后一条，引用和 @ 只带在第一段，丢了的这一步只记运行日志）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 106 | 她回的那一条照投影：`turn.started` 的 `triggers` 的最后一条，`turn.joined` 并进来的换成它的最后一条；接着开的一轮照找回的那几条（第 101 条） | 施工单「要定的」第 1 条；和核心记 `tool.call` 的 `by` 一个取法（`providers.md`「是谁要的」），她这时看到的最新那一条才是她在回的；一条消息只能引用一条 | 引用第一条；不引用 |
| 107 | 丢了的不发、不入队、不另记事件，运行日志一行 `INFO reply dropped venue=… why=… chars=…`，不记原文 | 施工单「要定的」第 3 条；O-25 中入队的只有过了链要发的（「出站队列」第 1 条），丢了的没进过队，没有结局可记；正文不进运行日志（第 12 条） | 记 `ext.im.venues.*`（多一种状态，没人读） |
| 108 | 实际要带的引用、@ 只带在拆出来的第一段；@ 段后面跟一个只有空格的文字段 | 施工单「要定的」第 2 条：每段都带，群里刷屏；旧版也只带第一段。@ 段和后面的字挨着画，旧版发一个空格隔开，客户端不一定自己隔 | 每段都带；空格接在字前面（`venue.delivered` 记的字就和发的不一样了） |
| 109 | 引用的编号、@ 的号照原样写成字：编号是 `message.user` 的 `venue.msg`，号是发的人的平台身份 `qq:<号>` 的后一段 | 旧版的教训：引用的编号原样还回去，自作聪明换写法的，对端不声不响地丢掉引用；OneBot v11 段的数据本来写成字，NapCat 两种都收 | 写成整数 |
| 110 | `Since` 的三格：`others` 照序号数她回的那一条以后的人说的话，发它的人的不算；`elapsed` 是本机此刻减那一条的 `at`；`last_is_own` 照序号比她发出去的最后一段和最后一条人说的话，她的一段照她说它的 `message.assistant` 的序号。都照投影，纯逻辑 | 都是日志里有的，桥重启照样算得出；`at` 是核心记下的时刻，和本机的钟是同一台机器的；回执要等平台答，发出去到回执之间进来的人话在日志里排在回执前面，可群里她那一段在前，照回执比会多带一个引用（CI 的 macOS 上撞出来的，2026-10-09） | 照平台的消息编号比先后（QQ 的编号不保证递增）；桥自己数；照 `venue.delivered` 自己的序号比；I-64 起另照交给 NapCat 的那一刻记她的位置，带不带也挪到那一刻定（打字停顿以后写好和发出差好几秒） |
| 111 | 她一轮里连着说的后一句（群里最后一条是她自己的）照出站链的规矩带引用，不另改 | 群聊内核的规矩（`chat.md` 第五条第 4 条，旧版同样）：她连着说话时靠引用分清在回谁；真跑看得到，测试照它写 | 一轮里只有第一句带 |
| 112 | 群里这一回合已经发出去的照投影里这一轮入队了的她的话（`ext.im.venues.queued` 里 `kind` 是 `reply` 的正文）：桥入队记成了就先算进投影，日志推来的同一段照正文认（这一轮已经有一样正文的不再加），桥重启照日志补。拆成几段的照段比，整句重复比不出来（出厂一段 3000 个字符，很少拆）。`superseded.rs` 里她连着说的后一句带不带引用不看（剧本说得快，前一句回执记没记下不一定，引用照回执算，那条测的是回给谁）。O-25 上照 `venue.delivered`、前一句 NapCat 还没回的不算，是过渡，O-25 中收掉 | 施工单 O-25 中「要定的」第 5 条：日志推来的入队事件可能比她下一句话晚到（她说得快），只靠日志会漏；先后照入队，没有「前一句 NapCat 还没回、下一句已经来了」的空当；正文一样的两段对去重是一回事 | 只照日志推来的（还有空当）；照 `venue.delivered`（O-25 上的过渡） |
| 113 | 私聊这一回合已经发出去的照桥这一轮自己入队了的那几段（`Spoken`：入队记成了就记上，内存里一个会话一份，换回合就清，桥重启就丢）；私聊也照 `plain`、`split`（这个私聊套出来的 `Params::split_chars`）拆段，不记 `venue.delivered`（2026-10-09 主会话定；O-25 中改成入队时记，施工单 O-25 中「要定的」第 4、5 条） | 私聊的订阅不补从前的（「怎么走」第 9 条），照日志算不了；私聊没有 `venue.delivered`，记了会改她私聊里看到的渲染 | 私聊不去重；私聊也从头订阅（多补一遍私聊的整个日志）；私聊也记 `venue.delivered` |
| 114 | 命令回执不过出站链；群里撤的是斜杠命令发回去的那一句（成了的回执、被拒的那一句），限流的提示不撤；撤是另起的任务（等几秒、撤），撤的时候照那个机器人号那时的连接；几秒放 `bridge.json` 的 `receipt_recall_seconds`（出厂 3）。O-25 中：回执和别的一样入队，等 NapCat 回应在照先后交回的那一串里，回了编号才另起撤的任务（第 119 条） | 回执是核心写的，不是她的话；被拒的那一句也是机器人的内部状态（18 第十节「群里不留机器人的内部状态」）；等几秒放进照先后交回的那一串，她后面的话记 `venue.delivered` 要跟着等 3 秒；中间断了重连的照新连接撤；秒数是桥这个进程的，不按场所改（和判官的并发一样，`chat.md` 第八条施工时定的第 5 条） | 被拒的不撤；放进 `sending`；按场所改 |
| 115 | 测试的模型替身另写一个（`support/speaking.rs`）：一次回复里能既说一句、又调一件不存在的工具（内核当场答「工具不存在」、接着请求），能等测试放行再说 | 去重要「同一回合说两句」，剧本（`Script`）的一次回复要么只说话、要么只调工具；引用、@ 要她还没开口时群里先说几句、等够时候。核心的测试替身不动 | 改核心的剧本 |

**施工时定的**（O-25 中，2026-10-09；施工单「要定的」六条照推荐定：排着的 60 秒过期、放 `bridge.json`，全员禁言不认，桥重启时入队了没结局的不补发，私聊不记 `venue.delivered`，去重入队记成了就算上，禁言的复查随 quirk 那一步）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 116 | 出站队列分两块：排着、过期、禁言到期、回应算成什么是纯逻辑（`route/queue.rs`，钟由调的一方交进来，停住的钟测）；入队、交出去、记结局的（`route/sending.rs`）、记禁言的（`route/muted.rs`）跟核心、NapCat 打交道；`route.rs` 只登记、接线 | 一个模块一种职责，纯逻辑好测；`route.rs` 本来就快 400 行 | 写进 `route.rs`；各条小路（回话、提示、回执）各自排 |
| 117 | 禁言只记在投影里（照日志算），队不另记一份；门开没开当场照投影和连着的号算 | 一份账：桥重启照日志重建，不会两份对不上；进站链的 `Ctx.muted` 和出站照的是同一份 | 队里另记一份禁言到什么时候 |
| 118 | 时刻都照本机的钟（`Timestamp`）：入队的时刻、过期、禁言的 `until`；定时照最早的那一刻换算成时长睡 | `until` 要写进日志（绝对的时刻），和事件的 `at` 一种写法；一种钟好算，和 `asleep`、`elapsed` 一样照本机的钟 | 过期照单调钟（两种钟混着算） |
| 119 | 回执也在照先后交回的那一串里等回应，回了编号才另起撤回的任务（只等几秒、撤），第 114 条跟着改 | 回执也要记失败，结局走同一条路交回来；等回应是毫秒级，会卡住后面的是那几秒的等，那一截照旧另起 | 回执的等回应和撤回一起另起（失败要另一条路交回来记） |
| 120 | 失败的原因照调用的错分：回了失败是 `rejected`，`detail` 照回应的 `message` 去掉首尾空白（空的不写），截到 200 个字符；等不到是 `timeout`；写不进、断了是 `disconnected`。`CallError::Failed` 改成带回应原文（JSON），不再写成字 | 施工单「出站队列」第 4 条；`message` 是 NapCat 给人看的原因；带原文才取得出它 | 照 `retcode` 分；`detail` 写整个回应 |
| 121 | `group_ban` 只认禁的是她的；`duration` 读法同号（整数、写成整数的字），没带的、负的不认；0 当解禁 | 施工单「要定的」第 2 条；NapCat 解禁有的报 `lift_ban`、有的报 `ban` 带 0 | 没带 `duration` 的当一直禁着 |
| 122 | 禁言的 `until` 照收到通知时本机此刻加 `duration`，不照事件的 `time` | 判禁言、定时都照本机的钟（第 118 条）；平台给的时刻是另一台机器的，差几秒就早解禁或者多排几秒 | 照事件的 `time` 加 |
| 123 | 一个函数把所有排着的会话看一遍（入队以后、连上了、记了禁言或解禁、定时醒了都调它），不照号、照会话挑 | 排着的不多（过期 60 秒）；一处管先后、过期、门开没开，不会这里发了那里漏了 | 连上了只看这个号的会话；解禁只看这个群 |
| 124 | 排着的过期写 0 起不来（同队列写 0） | 0 的意思是排不住：入队时刻加 0 不晚于此刻，门开着的也来不及交，一条都发不出去；写 0 多半是写错 | 0 当不过期；0 当不排、发不出去的马上作废 |
| 125 | 门开着的也先入队、再照先后交（入队以后看一遍）：先把过期的记了，再交门开着的 | 排着的还没交时（刚连上、`until` 刚到、定时还没醒）新来的不插队；过期的先记，日志里一眼看得出哪几条没发 | 门开着的跳过队直接发 |
| 126 | 机器人号连上了经读出来的消息那一条队告诉跟核心的那一头（`Event::Connected`）；那一头不收了（桥在停）的，这条连接不再读 | 和消息同一条队，先后一致：连上以后来的消息排在它后面；不另开通道 | 另开一条通道；跟核心的那一头定时看连着的号 |
| 127 | 测试里要等过期的，抄一份资源目录、改小 `queue_expire_seconds`（真核心拉起的桥读核心的资源目录）；假 NapCat 多一种一律回失败的（`refusing`），应答挪进 `support/answering.rs`（`group.rs` 再加就过 500 行） | 出厂 60 秒，测试不能一跑几十秒；断言结果，不断言耗时 | 测试等 60 秒；桥另认一个改数的环境变量（为测试改产品） |
| 128 | 认 `group_ban` 并进 `onebot.rs`，和撤回挨着（`read` 里通知先认撤回、再认禁言），不另开 `im/notices.rs` | 施工单说看行数定：加上以后 300 来行；两种通知各一个小函数，分开反倒要多一处登记 | 另开 `im/notices.rs`，撤回一起挪过去 |

**施工时定的**（O-25 下，2026-10-09；施工单「要定的」五条照推荐定：一段一块，带那一段的开头，桥重启时贴着的不摘，贴在她要回的那一条，判下来要回才贴）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 129 | 退信接在 `sending.rs` 记 `failed` 的后面，不另开模块；模板随出厂数据起来时读（`rules/facts.rs`，`Factory`），查过字段 | 退信只是失败那一步多一个调用；模板照判官的说明一起读，写坏了起不来，是打包的错，不会跑到一半才发现 | 另开 `route/undelivered.rs`；用的时候读文件 |
| 130 | 那一段的开头取去掉首尾空白以后的头 30 个字符；`detail` 没有的填空的 | 施工单「要定的」第 2 条：认得出是哪一句就够，30 个字符是中文一两句的开头；一份模板写不了「有才写」，`detail=""` 比多一份给模型看的字省 | 整段带；截 100 个字符；带 `detail` 的另一份模板 |
| 131 | 贴表情放 `route/reaction.rs`：记着贴着的（会话、序号 → 进了哪一轮、摘的信号），推来的 `turn.started`、`turn.joined` 记下进了哪一轮，`venue.delivered`、`turn.ended` 发摘的信号；一条一个另起的任务：贴、等信号或者到时候、摘。任务和撤回执的放在同一个任务集里（`Route` 的 `chores`，原来叫 `recalls`），崩了照「施工时定的」第 14 条停下 | 三种摘法谁先到算谁，放在一个任务里自己就只摘一次，不用另记摘没摘过；`route.rs` 只接线 | 跟核心的那一头定时看到期的（`wake` 多一种）；照投影算进了哪一轮 |
| 132 | `set_msg_emoji_like` 照 NapCat 的源码（`SetMsgEmojiLike.ts`：`message_id`、`emoji_id` 数或字都收，`set` 布尔）写：`message_id` 原样写成字（同第 109 条），`emoji_id` 照 `reaction_emoji` 的字；不带旧版的 `emoji_type: "1"`（NapCat 不读） | 查得到 NapCat 认什么就照它；编号原样还回去，不换写法 | 照旧版把编号换成整数、带 `emoji_type` |
| 133 | `session.respond` 成了才贴（回 `already_answered`、`not_ambient` 的不贴）；先记下贴着的，再收推来的 `turn.started` | 核心不开、不并的没人回，贴了只能等到时候摘；核心先推、后回应，推送留在 `Core` 里等桥办完这一条才收，进了哪一轮认得出 | `respond` 以前就贴 |
| 134 | 顶替接过去的：前一条贴着的当场摘掉，贴到这一条上 | 施工单「要定的」第 4 条：旧版挪到新的那一条；她要回的是新的那一条（引用也换成它） | 两条都贴着，到她回了一起摘 |
| 135 | 贴的表情、多久摘放 `bridge.json`（`reaction_emoji` 写成字，`reaction_seconds`）；0 秒是贴了就摘，不查 | 是桥这个进程的数，不按场所改（同第 114 条）；NapCat 把表情编号当字收；0 不会弄坏什么 | 放进场所规则；写 0 起不来 |
| 136 | 测试：假 NapCat 把 `set_msg_emoji_like` 另放一处（同撤回，不插进别的测试等的动作里），回成了、不占发出去的编号；她照台词说的替身（`support/speaking.rs`）记下每一次请求 | 别的测试等的动作不变；退信要看「正在跑的那一轮她下一次请求」，剧本的一次回复要么只说话、要么只调工具（第 115 条） | 改核心的剧本 |

**施工时定的**（测试的偶发红，2026-10-09，O-25 下顺手修，和 O-25 下分开提交）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 137 | `disciplines.rs` 里她回过的人接着说那一句（续聊），等那个群记下 `venue.delivered` 再发 | 续聊照她的回复算（投影里的 `venue.delivered`），测试等到 NapCat 收到她的话就接着说，那时桥还没记送达：桥先办这一条还是先记送达不一定（`select!`），先办的算不上续聊、只记下，测试等不到她回。O-25 下多了贴、摘表情的调用和几份新测试以后，两份测试程序并着跑 74 遍红了 5 遍（O-25 下以前的那一版并着跑 80 遍没红过）；改了以后 60 遍里没有这一条红的 | 桥判以前先等在路上的送达（为测试改产品）；拉长测试的等待 |

**施工时定的**（O-26，2026-10-09；施工单「要定的」五条照推荐定：照她的回复里的调用块认、`reason` 必填、理由不另记事件、`access` 是 `read`、登记被拒了记 `ERROR` 桥照跑）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 138 | 说明和答的两句随出厂数据读（`rules/tools.rs`，`Factory`：不在、写坏了起不来，`failure/factory`）；登记、答请求在 `core/provider.rs`；认「这一轮不说话了」在 `route/quiet.rs`。桥答得了哪几件、各自的 `access`、`venues` 写在 `rules/tools.rs` 的一张表里，说明照名字读 `tools/<名字>.json`，不照目录列 | 同判官的说明、退信的模板：给模型看的字随包走，写坏了是打包的错，起来时就发现；答它的代码在桥里，`access`、`venues` 跟着代码（核心自带的、记忆的工具也是代码里给访问类别）；目录里多一份桥不会答的，登记上了也只能回「不认识」 | 照 `tools/` 目录列出来登记；`access`、`venues` 另写进资源 |
| 139 | `provide` 经并着发的调用口发（多一步 `Caller::send`：写出去就交回等回应的那一段），写出去就接着起来；等回应、记运行日志的那一段放进 `serve` 的任务组 | 核心一个连接的请求照先后一条条办（`miyu-endpoint` 的 `connection.rs`），先写出去的先登记，之后 `venue.session` 造的会话就有它；不等回应：核心那一头慢了，或者是测试里不答别的请求的替身（`fake_core.rs`、`stdio.rs` 当核心的），桥都照样起来 | 等到回应再开监听；等回应设期限 |
| 140 | 核心发来的请求由读的一头当场答，回应另起一个小任务写，不交给跟核心的那一头 | 跟核心的那一头一件件办，等回应时来的都先留着：手上办着要等的事（`command.run` 这类）时，核心那边的回合干等；`skip_reply` 只要一句出厂的字，用不着那一头的东西。写回应另起任务：读的一头不会因为写不出去停下不读 | 交给跟核心的那一头照先后办；读的一头自己写 |
| 141 | 不认识的工具回的那一句另放一份资源 `tool-results/unknown.txt`，说法同核心的 `core/tool-results/unknown.txt` | 给模型看的字随包走，桥不读核心的资源；只有核心照旧的登记（登记缓存是桥的旧版本的）调到桥不再答的工具才用得到，平常不进请求，一次 9 个 token | 读核心那一份；回 JSON-RPC 的错误（核心照样把原话交给她，还是一句给模型看的字，没登记）；回空的结果（她看不出为什么） |
| 142 | 「这一轮不说话了」只记在桥的内存里：（会话，回合编号）的一张表，她的回复里有调用块就记上，推来那一轮的 `turn.ended` 清掉；私聊推来的事件都交给 `say_privately` 看（原来只看 `message.assistant`），收得到 `turn.ended` | 施工单「要定的」第 3 条不另记事件；群里桥重启照日志从头补，那一轮还在跑的照样认得出；私聊不补从前的，桥重启时正在跑、已经调过它的那一轮以后的话照发，少见、代价小 | 照投影算；另记 `ext.im.chat.skipped` |
| 143 | `skip_reply` 的说明两句、参数不写说明：249 字节，十六件时的边际份量 70 个 token | 第一稿参数带一句「一句话、只进日志」是 86 个 token（322 字节），短一点的 81；名字看得出是理由，不加。说明写清「这一轮写的都不会发出去」：同一条回复里又说话又调它的，她知道那些字不会发 | 参数带说明 |
| 144 | 测试：她照台词说的替身多一种「说一句、接着调 `skip_reply`」（`Line::skips`）；进程里的桥经内存里的管道连核心的那一层多两样：往桥推一条核心发来的请求、记下桥回核心的回应（`Relay::request`、`Relay::answers`）；资源目录能抄一份再改（`Home::spawning_edited`：说明改成核心不收的）。进程里的桥连的是本机套接字上的核心，`provide` 被拒（`not_a_provider`）照样收发：`relay.asked()` 头一个是 `provide`，`stdio.rs` 当核心的收到两行（握手、`provide`） | 不靠真模型、不另写答 `tool.call` 的假核心；本机套接字上的核心不认提供者，正好守着「被拒了照跑」 | 另写一个答 `tool.call` 的假核心 |

**施工时定的**（O-27，2026-10-10；项目主人同一天定：陌生人私聊不回，照旧版要有私聊白名单，「主人」叫终端管理员、「自己人」叫白名单成员，白名单成员能私聊、加好友自动通过、不受限流和睡觉、冲她来的直接回；施工单「要定的」三条照推荐定：类型名跟着改、白名单成员的私聊照场所规则、改叫法单独一个提交）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 145 | 好友请求只认白名单成员：终端管理员的号不在白名单里的不自动通过，要通过的把号也写进白名单 | 对应表在核心那边，桥手里没有；能问出来的只有 `venue.session` 的 `account`，可它对陌生人也照常造会话（归系统账号），为一个好友请求平白多一个会话；终端管理员多半早就是她的好友 | 每个好友请求都问一次 `venue.session`；请核心加一个「这是不是终端管理员」的问法 |
| 146 | 白名单成员的私聊 `venue.session` 照这个私聊套出来的场所规则带人格、预设、工作区；终端管理员、陌生人的不带 | 施工单「要定的」第 2 条：照场所规则（同群），不另设一处；终端管理员的私聊会话归他本人，「终端管理员能做的不变」，照旧照核心的默认 | 私聊一律照规则带（终端管理员的私聊也跟着变）；白名单成员另设人格、预设 |
| 147 | 白名单换了，私聊找过的会话都从「场所 → 会话」里忘掉，下一条重新问 | 桥只在头一次找会话时看属主和白名单，记下了以后不再看；不忘掉的话，删了的人照样接。只忘私聊：群的不照属主认人；终端管理员的再找回来还是那一个，同一条连接再订阅一次不重（`protocol.md` 的 `subscribe`），多问一次 `venue.session` | 每一条私聊都再查一次白名单（要另记哪些会话是因为白名单接的）；只忘删了的人（要从场所编号解出号） |
| 148 | `ext.im.chat.decided` 的 `standing` 写 `admin`、`whitelisted`、`member`；以前写下的 `owner`、`trusted` 照旧留在日志里，不改写 | 叫法改了，代码、界面、事件一个说法；还没有谁读回这一格（投影不看它），以后读的（后台页、回放）两种都认 | 照旧写 `owner`、`trusted` |
| 149 | 运行日志：陌生人的私聊记 `not admin or whitelisted, not taken`（原来 `not the owner, not taken`），白名单换了记 `whitelist changed count=…`（原来 `trusted changed`）；好友请求、群邀请见「好友请求」 | 跟着叫法和键名改；`owner` 在这里说不清是会话的属主还是终端管理员 | 照旧 |
| 150 | 场所规则 `allow = false` 的群，白名单成员照旧只记下（`chat.md` 第二条施工时定的第 2 条） | 项目主人这次放开的是睡觉、判官、限流、私聊，`allow = false` 是终端管理员说这个群不让叫她 | 白名单成员在群里也豁免 `allow` |

**后台页**（O-28 上，2026-10-10 项目主人定：接入通讯平台 在软件包列表里、带自己的页面，照 AstrBot 的插件；施工单「要定的」四条照推荐定：页面生成令牌、`settings.set` 交网页代存，方法叫 `status`、`connection.token`，字放 `page/texts.js`，端口写完等推送生效再调 `status` 看实际的；设计 30 第十三节，`package-pages.md`）：接入通讯平台 的设置和状态做成网页「软件后台」里它自己的页面。页面是包里的静态文件，跑在网页给的隔离框里：读写接入通讯平台 自己的设置项、调桥登记的方法，别的都碰不到。桥自己的网页随 O-28（下）去掉，设置和状态只在这里（第二条）。不占编号的几段同「提供者和不说话」。

1. **清单**：`im/package.toml` 写 `[package] icon = "message-circle"`、`[page] dir = "page"`（I-179 起改成 `server = true`、`page/` 删了，见第一条表格那一行）；包目录照 `Found::files_dir` 算，出厂的是资源目录的 `packages/im/`，页面在 `im/page/`，入口 `index.html`（`package-pages.md`「清单多的几格」第 3 条）。
2. **桥登记的方法**（`core/methods.rs`）：
   - **登记**：开好监听、桥手里的状态（`running.rs` 的 `Running`，O-28 下从 WebUI 的 `Web` 挪出来）造好以后（这时才齐：NapCat 的连接表、实际听的端口、最新的配置），先把它交给答方法的那一头，再经并着发的调用口发 `package.methods {"methods": [{"name": "status"}, {"name": "connection.token"}, {"name": "chat.action"}, {"name": "chat.venue"}, {"name": "chat.send"}, {"name": "cards.get"}, {"name": "cards.save"}]}`（不写 `timeout_ms`，照核心的 30 秒；`qq.*` 是给别的包调的，O-42、O-56，「给别的包调的方法」；`cards.*` 是场所卡片的，O-58 上，「场所卡片」）。和 `provide` 分开，桥每次起来、连上核心都发。写出去就接着起来，不等回应（同 `provide`，第 139 条）：成了记一行 `INFO methods registered count=…`；被拒的（进程里的测试经本机套接字连核心，回 `not_an_extension`）记一行 `ERROR methods not registered reason=… detail=…`，桥照跑：后台页调不到方法，别的照旧（第 154 条）。
   - **答**：`method.call {"method", "params"}` 和 `tool.call` 一样由读的一头当场答（第 140 条，`core/provider.rs` 交过来；给别的包调的两个照推送交给跟核心的那一头，O-42）：`{"jsonrpc": "2.0", "id": <原样>, "result": …}`。
   - `status`：不看参数，回 `{"napcat": {"connected", "implementation", "version", "self_id"}, "listen": 端口, "path": "/ws", "token": "set" | "none", "platform": "qq"}`：照桥手里最新的（不读盘，`Running::status`；`napcat`、`listen` 和状态文件照的同一份）：`napcat` 是连着的号里最小的那一个，问到了是哪个实现的才带 `implementation`、`version`，没连着的只有 `connected: false`；`listen` 是实际听的端口（推送换过的照换过的）；`token`：桥手里有令牌的 `set`，没有的 `none`（第 41 条）；`path` 是 NapCat 那边地址的路径，照 `bridge.json` 的 `paths` 里最短的那个（出厂 `/ws`，第 152 条）；`platform` 白名单成员页拼 `qq:<号>` 用（第 151 条；I-70 中上起挂几个驱动的是第一个的，另带 `platforms`：挂着的几个平台的名字，照先后）；`misread`：没认出来的配置项的键（O-41 补，「场所规则和出厂数据」第 8 条），空的不带这一格。I-81 下起多 `connections`：每个连接的 `host`、`listen`（实际听的端口）、`token`（`set`、`none`），照连接表的先后；顶上的 `host`、`listen`、`token` 是头一个连接的。`connection.token` 收 `port`：连接表写了的交那个端口的令牌，没写端口的交头一个的。
   - `connection.token`：不看参数，回 `{"token": "<值>" | null}`：照桥手里最新的；令牌随时能看、能复制（2026-10-08 项目主人定，原来桥自己的网页的 `/token`）；运行日志一行 `INFO page token read`，不记值。令牌是桥自己的凭据，由桥经核心交给管理员在后台页上看（`package-pages.md`「还没有的」第 2 条：核心不为后台页开交出密钥的口子）。
   - 不认识的方法：回 JSON-RPC 的「没有这个方法」`{"code": -32601, "message": "unknown_method", "data": {"reason": "unknown_method"}}`（核心交回 `method_failed`，`data.code` 是 -32601），记一行 `WARN page method not understood method=…`。答方法的那一头还没拿到桥手里的状态时来的（核心只转登记了的方法，登记在交进状态以后，照说来不了）也这样回（第 153 条）。
3. **页面**（`im/page/`，原生 JS 的模块，`index.html` 照 `type="module"` 载 `app.js`）：只经网页交来的 `MessageChannel` 照 JSON-RPC 说（`package-pages.md`「框和网页之间怎么说」：`context`、`settings.get`、`settings.set`、`call`，推送 `settings.changed`、`theme.changed`）。通道只交一次，页面是单页：两个页签在页里切，不跳页（第 155 条）。
   - **起来**：等网页交通道（`{"miyu": "port"}` 带的那一头），先 `context`：照 `language` 挑字、照 `theme`、`colors` 上色；再 `settings.get`、`call status`，画「连接」页。通道没来之前只有一句「正在连」（字照浏览器的语言挑）。
   - **样子**：没有网页软件的顶栏、左栏（框外是网页的），页顶一排两个页签「连接」「白名单成员」，下面是卡片，页名不另写一行（页签就是）；框撑满网页右边一栏，页面自己滚；字体、按钮、卡片照原来桥自己的网页，看着和网页软件是一家（第 163 条）。颜色：`context` 带了 `colors` 的照它（`accent`、`surface`、`surface_2`、`text`、`text_soft`、`line`、`danger`），没带的照 `theme` 用页面自己的两套（浅色「晨光」、深色「tokyonight」，同网页软件）；`theme.changed` 来了跟着换（第 160 条）。
   - **「连接」**：
     - NapCat 的状态照 `status`，每 5 秒调一次：「已连上」带实现、版本、机器人的号；「没连上」；调不到的「看不到桥的状态」带原话。
     - 没令牌时页顶的三步（生成令牌、在 NapCat 里填地址和令牌、等它连上）：`status` 的 `token` 不是 `set` 时出来，出来了就留到 NapCat 连上，令牌设好了第一步打勾划掉；令牌早就设好、只是没连上的不出来（2026-10-08 定：生成以后还有两步要做，这时收起，人不知道下一步）。
     - NapCat 那边要填的：地址 `ws://127.0.0.1:<listen>/ws`（照 `status` 的 `listen`、`path` 拼）带「复制」；令牌照 `status` 的 `token`：`set` 的「已设 ········」（`settings.get` 的值是 `{env}` 引用的写「照环境变量 <名字>」），「显示」（调 `connection.token`，显示在那一行，按钮变「收起」）、「复制」（调 `connection.token` 放进剪贴板）、「换一个」（先在页面里的对话框问一句，「取消」「换一个」，先停在「取消」上）；`none` 的「没设」和一个主按钮「生成」，不问。生成、换：页面 `crypto.getRandomValues` 生成 32 个字节写成十六进制，`settings.set {"changes": [{"key": "im.token", "value": "<十六进制>"}]}`，网页先 `secret.set` 存成密钥、再写成引用（`package-pages.md` 方法表 `settings.set` 那一行）；成了把生成的这一个显示在那一行（第 157 条），再调 `status`。消息格式「数组」。
     - 复制：先用 `navigator.clipboard`，框里用不了的退到选中一段字 `document.execCommand("copy")`；都不成的不说，令牌按「显示」自己选（第 158 条）。
     - NapCat 的端口：一格数字（1024 到 65535，超出的浏览器先拦）和「保存」，`settings.set {"changes": [{"key": "im.qq.listen", "input": "<格里的字>"}]}`；写错的网页交回核心的问题，照原话说在下面。成了等桥收到推送当场换（第一条第 1 条，O-20）：隔 0.5 秒调一次 `status`，`listen` 是新端口的说「NapCat 的端口换成了 …，NapCat 那边的地址也要跟着改」；10 次（5 秒）还不是的说「端口 … 被占了，桥照旧用原来的端口」（第 156 条）。
   - **「白名单成员」**：`settings.get` 的值 `im.whitelist`，这个平台（`status` 的 `platform`）的身份一行一个号；号的规矩、标错（不是 1 到 20 位数字、以 0 开头的「号只能是数字，不以 0 开头」，同一张表里重复的「这个号重复了」）、空着的行不算、有标着的不让存、「加一个」「删」、没改动灰着「保存」（号的规矩：桥照整数拼 `qq:<号>`，`0123` 写进去永远对不上；刚按「加一个」的空行不标，免得扰人）；保存整张写回 `settings.set {"changes": [{"key": "im.whitelist", "value": [...]}]}`，别的平台的身份照原样留在前面（页面只管这个桥的平台，不把别处写的冲掉）。成了说「存好了」、重读重画；没成的照原话说在表下面，表里的东西不丢。表空着时「还没有白名单成员。」。页上一句：终端管理员（这台机器的账号对应的 QQ 号）在网页的「高级」页里改，这里只管白名单成员。没有「已经是终端管理员」那一句：页面读不到终端管理员对应表（`external.bindings` 是核心的配置项）。
   - **设置项变了的推送** `settings.changed`：重读 `settings.get`；「连接」页重画令牌那一行，白名单成员表没改动的重画，有没存的改动的留着（第 161 条）。
   - **出错**：`context`、`settings.get` 不成的，整页一句原话、一个「重试」；`call`、`settings.set` 不成的说在那一张卡片下面（`没成：<原话>`，原话照网页回的错误的 `message`，带 `data.problems` 的一条条接在后面）。
4. **页面的字**（`page/texts.js`）：框里连不了网（`connect-src 'none'`），读不到 `human.get`，三种语言的字放进页面自己的一个模块：`export const TEXTS = ` 后面是一段 JSON（`{"zh": {…}, "en": {…}, "ja": {…}}`，测试照它读、比三种的键），照 `context` 的 `language` 挑，不认识的照英文；`ja` 是日文（O-45，同「给人看的字」；原来照英文写，第 159 条）。字段写 `{名字}`。字只住在这里：O-28 上照桥自己的网页的 `web/` 那几句搬来（O-28 下那几句随桥自己的网页从 `human/*.json` 删掉），编号去掉 `web/`，白名单成员那几句的 `web/people/` 改成 `whitelist/`（`whitelist/title`、`hint`、`empty`、`number`、`add`、`remove`、`bad-number`、`duplicate`）；`fill/url` 写成 `ws://127.0.0.1:{port}{path}`（路径照 `status`）；`loading` 说「正在连接入通讯平台…」「Connecting to Connect Messaging…」。多的几句：

| 编号 | 中文 | 英文 |
|---|---|---|
| `nav/whitelist` | 白名单成员 | Whitelist |
| `napcat/unknown` | 看不到桥的状态：{reason} | Bridge status unavailable: {reason} |
| `whitelist/admins` | 终端管理员（这台机器的账号对应的 QQ 号）在网页的「高级」页里改，这里只管白名单成员。 | Terminal admins (QQ numbers that are a local account here) are set on the Advanced page of the web UI; this page only manages the whitelist. |
| `ports/listen-in-use` | 端口 {port} 被占了，桥照旧用原来的端口。换一个再保存。 | Port {port} is in use, so the bridge keeps its old port. Pick another one and save again. |

5. **桥自己的网页**：O-28 上两份页面并存；O-28 下去掉了（第二条），`human/*.json` 的 `web/` 那几句一起删，页面的字只在 `texts.js`。

**守着它的**（O-28 上）

- 后台页（真核心拉起真桥，`backstage.rs`）：桥起来以后核心的 `package.list` 里接入通讯平台 带 `icon: "message-circle"`、`page: true`；头经 `package.call` 调 `status`：NapCat 没连上时 `connected: false`、`listen` 是实际的端口、`path` 是 `/ws`、`token` 是 `set`、`platform` 是 `qq`，假 NapCat 连上以后带实现、版本、号；调 `connection.token` 回密钥里的令牌，`im.qq.token` 去掉以后（`config.set` 恢复默认）`token` 是 `none`、`connection.token` 回 `null`；没登记的方法核心不转、回 `unregistered`；`package.file` 拿得到 `index.html` 和页面目录里的每一份文件，字节和出厂的一样。运行日志有 `methods registered count=2`、两行 `page token read`，不带令牌的值。测试当核心跑真的 `serve`（`backstage.rs`）：握手以后发的 `package.methods` 是两个方法、不写时限；直接发来的 `method.call`：不认识的回 -32601、`unknown_method`，运行日志 `page method not understood method=…`；`status`、`connection.token` 照握手交的（没交令牌的 `none`、`null`）。
- 同一条连接上另拿的调用口编号不撞，回应各拿各的（`src/core/caller/tests.rs`，第 165 条）。
- 答方法（`src/core/methods/tests.rs`）：`package.methods` 的参数是两个方法、不写时限；状态还没交进来的、不认识的方法回 -32601、编号原样。核心发来的 `method.call` 交给它答，推送照旧交回（`src/core/provider/tests.rs`）。
- 页面的文件（`page.rs`）：每一份 `.js` 照模块过 `node --check`（机器上没有 `node` 的跳过、印一句，第 162 条）；`texts.js` 读得出，三种语言的键一样多、一样名；页面脚本里 `say('…')` 用到的编号三种语言都有；`index.html` 照 `type="module"` 载 `app.js`。
- 页面的样子靠人看：本地的测试页把 `index.html` 放进 `sandbox="allow-scripts allow-forms"` 的框、照通道喂假的回答，无头浏览器截图（O-28 上施工单「验收结果」）。

**施工时定的**（O-28 上，2026-10-10）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 151 | `status` 多一格 `platform`（同原来的 `/status`） | 白名单成员页拼 `qq:<号>`、认这个平台的身份要平台的名字；平台的名字只写一处（第一条「施工时定的」第 16 条），页面里不再写一份 `qq` | 页面里写死 `qq` |
| 152 | `status` 的 `path` 照 `bridge.json` 的 `paths` 里最短的那个，一样短的取先写的 | 桥认的路径住在 `bridge.json`；页面上写短的那个（两个桥都认，短的好填，2026-10-08 项目主人定） | 写死 `/ws`；取最后一个（换了先后就变） |
| 153 | 方法在读的一头当场答（同 `tool.call`，第 140 条）；桥手里的状态造好以后交进去（`Methods::ready`，`OnceLock`；O-28 下交的是 `Running`），`package.methods` 跟在后面发；还没交进来时来的照不认识的回 | 读的一头在握手时就起来了，那时连接表、端口、配置都还没有；核心只转登记了的方法，登记在交进状态以后，那一支照说走不到，不为它另设一种错 | 交给跟核心的那一头照先后办（手上可能正等着别的回应）；另回一种「还没好」的错 |
| 154 | `package.methods` 写出去就交回等回应、记运行日志的那一段，放进 `serve` 的任务组（同 `provide`，第 139 条）；被拒了记 `ERROR`，桥照跑 | 后台页调不到方法不该让 QQ 也断了；进程里的测试经本机套接字连核心，核心回 `not_an_extension`，正好守着「被拒了照跑」 | 等到回应再接着起来；被拒了退出 |
| 155 | 页面是单页：两个页签在页里切；页面的节奏（5 秒调一次 `status`，端口存好以后隔 0.5 秒看一次、看 10 次）写在 `app.js`、`connection.js` 顶上 | 通道只交一次，跳页就断了（`package-pages.md`「框和网页之间怎么说」第 1 条）；节奏是页面自己的，同原来桥自己的网页 | 一页一个 HTML；节奏放进设置项 |
| 156 | 端口存好以后照 `status` 的 `listen` 认换没换成：5 秒里变成新端口的说换成了，到时还不是的照被占说 | 推送是异步的，`settings.set` 回了桥不一定换完；被占的桥照旧听原来的端口、只记运行日志（第一条「施工时定的」第 39 条），`status` 没有别的格说被占。施工单「要定的」第 4 条：不另调 apply | `status` 多一格 `in_use`（要桥另记一份换不成的端口）；另登记一个 `apply` 方法 |
| 157 | 生成、换令牌：`settings.set` 成了直接显示页面生成的那一个，不再调 `connection.token` | 网页存好、核心推给桥（`extension.config`）和核心转来的 `method.call` 在桥里走两条路：推送经跟核心的那一头交给 `serve`，方法由读的一头当场答，刚写完就调可能拿到旧的；生成的那一个页面手里本来就有 | 写完调 `connection.token`（会看到旧的）；等几百毫秒再调 |
| 158 | 复制先用 `navigator.clipboard`，不成的退到选中一段字 `document.execCommand("copy")`；都不成的不说 | 框是沙箱、来源是空的，`navigator.clipboard` 要框外给 `clipboard-write` 的许可（图纸的框没给）；退的那一种在用户按下按钮时还能用；令牌能「显示」，人可以自己选 | 只用 `navigator.clipboard`（框里多半复制不了）；请网页给框加 `allow="clipboard-write"`（网页的会话的事，记进风险） |
| 159 | `texts.js` 写成 `export const TEXTS = <JSON>;`：前面只有注释，JSON 里不写注释、不写结尾的逗号；语言照 `context` 的 `language` 的头一段（`zh-CN` 算 `zh`）挑，不认识的照英文 | 测试不用 JS 引擎就读得出、比得了三种的键；网页的 `language` 是它的界面语言，写法照网页 | 三份 `.json`（框里不能联网，读不到）；写成普通的 JS 对象（测试要 JS 引擎才读得出） |
| 160 | 颜色：`context`、`theme.changed` 带 `colors` 的照它写进 CSS 变量，没带的照 `theme` 用页面自己的两套；`<html>` 上记 `data-theme` | 跟着网页这时的样子，网页换主题时跟着换；网页没给颜色的也分得出明暗 | 跟着 `prefers-color-scheme`（框里的明暗不一定是网页选的那一种） |
| 161 | `settings.changed` 来了：重读；白名单成员表有没存的改动的不重画 | 自己存好也会收到推送，别处改了也要看到；人正改着的表被推送冲掉不对（没存的改动留着） | 一律重画；不理推送 |
| 162 | 页面脚本的语法检查写成桥的一个测试（`page.rs`）：每一份 `.js` 经标准输入交 `node --check --input-type=module`；机器上没有 `node` 的跳过、在标准错误上印一句 | 页面没有构建工具、没有测试框架，写坏了一个字整页就白了；照模块读：严格模式、`import`/`export` 照模块认。三台 CI 的机器都带 `node`；不加依赖、不动门禁 | 写进门禁（门禁不该要 `node`）；靠人记得跑 |
| 163 | 页面不画顶栏、左栏，页签在页顶，页名不另写一行；卡片、按钮、字体照原来桥自己的网页（和网页软件一家） | 框外是网页的「软件后台」，网页有自己的顶栏、菜单；样子要和网页一家 | 照搬桥自己的网页的骨架（框里多一套菜单） |
| 164 | 白名单成员页不画终端管理员表，也不说「已经是终端管理员」 | 终端管理员的平台账号在核心的「高级」页改（项目主人 2026-10-10 定，施工单）；`settings.get` 只给这个包自己的项，页面读不到 `external.bindings` | 经桥再登记一个方法交出对应表（桥手里没有） |
| 165 | 同一条连接上的调用口共用一个序号，放在 `Waiting` 上（O-28 上碰到的：登记方法和登记工具撞号，后台页那条测试离了它就红） | `Core::caller` 每次另造一个调用口，原来序号在调用口上、各从 1 数：登记工具、登记方法都编成 `<前缀>-side-1`，等着的表里后写的顶掉先写的，回应交错了人、或者没人等（桥的运行日志里时有时无 `methods registered`）（问判官的调用口也从 1 数，起来时撞上的机会小，一直没露出来） | 只造一个调用口、到处传（`route` 那边要改一串参数） |

**施工时定的**（O-28 下，2026-10-10；施工单「要定的」三条照推荐定：`miyu im web` 去掉、旧配置里的 `im.web` 照不认识的键报；第 2 条施工时照实改，见第 166 条。`miyu im web` 随 O-28 补加回来，改成打开网页软件里的后台页，2026-10-10 项目主人定，见第 173 条）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 166 | 桥照旧依赖 `miyu-webserve`，只用它的 `open::Core`、`CoreCommand`：`start`、`stop`、`restart`、`status` 照终端的样子连核心、一问一答（施工单「要定的」第 2 条原想整个不依赖，施工时发现 `control.rs` 用着它，照推荐定、留痕） | 18 第三节「抽成两边共用的库，不抄一份」：照终端的样子连核心网页软件也用这一份；给页面、`/ws`、Host 那几样桥不再用 | 抄一份进桥（两份要守）；挪进 `miyu-ipc`（动网页软件用的 crate，不是这一步的事） |
| 167 | 推来的端口被占：桥照旧听原来的，不再另试；人在后台页上换一个再存，配置变了核心再推 | 原来靠页面调 `/apply` 再试一次；后台页照 `status` 说被占、请人换一个（第 156 条），同一个值再存核心不推，要再试得另开一个口子，不值 | 登记一个 `apply` 方法；隔一阵自己再试 |
| 168 | 桥手里的状态挪进 `running.rs` 的 `Running`（原来在 WebUI 的 `Web` 上）：实际听的端口、连接表、最新的配置、桥自己的数、换端口的锁和送新监听的口子；`status` 的数据是 `Running::status`，换端口在 `running/rebind.rs` | 后台页的方法、状态文件、换端口都要它，不随网页去掉；放一处 | 放进 `core/methods.rs`（状态文件、`serve` 也要，答方法的那一头不该管换端口） |
| 169 | 状态文件去掉 `web`；`status` 说 NapCat 那边的地址（`status/listen`），接一句设置和状态在网页的软件后台（`status/page`，三种语言；O-28 补改了说法和时机，第 174 条） | 网页的端口没了；人从终端看状态时要知道去哪里改 | 只印地址（不知道去哪改）；印网页的地址（网页的端口不归桥管） |
| 170 | 旧配置里写着 `im.web` 的：照不认识的键报（核心现成的），不迁移；握手交来、推来的 `im.web` 桥也不认 | 还没发布（施工单「要定的」第 3 条） | 迁移；悄悄忽略 |
| 171 | `notice/no-token` 改成到网页的软件后台生成令牌，带打开它的命令（O-28 补起是 `miyu im web`） | 「连接」页现在在后台页；带上命令，人照着就能打开 | 只说去后台页（不知道怎么打开） |
| 172 | 测试：进程里的桥看状态照状态文件和后台页的 `status`（测试当核心发 `method.call`，`support::page_status`）；挑空端口的 `on_free_port` 只挑一个；核心的替身只答握手 | 原来经 `/status`、`/apply`、两个端口；去掉以后照桥现在给的看 | 留一个只给测试的 HTTP 口子 |

**施工时定的**（O-28 补，2026-10-10；项目主人同一天定：`miyu im` 是接入通讯平台 自己的命令，打开它的页面也该在里面，`miyu im web` 就好，`start` 的时候也印怎么打开；施工单「要定的」两条照推荐定：跑旁边的 `miyu web --package im`、找不到 `miyu` 说清楚退出码 1）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 173 | `web` 跑 `miyu-im` 真实位置旁边的 `miyu`（找法和拉起核心的同一个），参数只有 `web --package im`，标准输入输出照原样接着；退出码照它的，放不进一个字节的、被信号停下的算 1（照 `miyu web` 转给网页软件的写法）；`miyu` 跑不了的说 `web/no-miyu`（带路径和系统说的原因，照系统的语言），退出码 1；不连核心、不读数据根；`web` 后面多带的是用法不对 | 打开网页、登录、找后台页都是网页软件的事，桥不另做一份；`miyu` 和 `miyu-im` 本来装在一起（`miyu im …` 就是这样转过来的）；跑不了只有不在、不让跑两种，带上系统的原因一句说得清 | 照 `PATH` 找 `miyu`（别的程序冒充得了，同 `packages.md`「转交」）；把 `--print`、`--port` 这些也转过去（施工单只要 `miyu im web`，要了再加）；不在、不让跑分两句 |
| 174 | 设置在哪那一句（`status/page`）改说「设置和状态在网页里：miyu im web」；`start`、`status` 说完一律跟在末尾：关着、正在起来、停下了的也说，`restart` 不说；不再跟在 NapCat 的地址后面（`describe` 不管它） | 人要去那里设令牌、改端口，关着、端口被占停下时最要知道去哪改；`start` 起好了说怎么打开（项目主人定）；`restart` 施工单没要，重启是改完了设置以后的事 | 只在跑着、状态文件对得上时说（关着的不知道去哪设令牌）；`restart` 也说 |
| 175 | 测 `web` 的 `miyu` 是替身：Unix 上一段 shell，经 `sh` 写（测试进程不拿着写端，别的测试这时起的进程带不走，跑它不撞 ETXTBSY：直接写撞过），Windows 上一份 `.cmd`；真的程序找旁边带 `.exe` 的，那一条只在 Unix 上跑（`miyu-im` 硬链接进 `target/tmp`，和 `target/debug` 同一个文件系统） | 三个平台都测得到转交的参数和退出码，不加给测试用的程序 | 加一个给测试用的 `[[bin]]`；开一个只给测试的环境变量指 `miyu` |

**施工时定的**（O-31，2026-10-10；工具和规矩照 18 第十一节；施工单「要定的」四条照推荐定：目标从叫她做的那条的引用、@ 取，秒数 0 到 2592000、0 是解禁，不能做的回一句 `error: true`，名字 `recall`、`mute`、`poke`）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 176 | 做不做、对谁做是纯逻辑 `route/platform.rs`（照叫她做的那条、谁叫的、投影交出的几样定），收投影、问身份、调 NapCat、答核心在 `route/acting.rs`；三件的名字、`access`、`venues` 照旧写在 `rules/tools.rs` 那张表里（第 138 条） | 谁能叫、能动谁是群管的规矩，要往坏里测（冒充、目标是她自己、群主）：纯逻辑的测得全；I/O 那一段照贴表情、回执撤回的写法 | 写在 `provider.rs` 里（那里没有投影） |
| 177 | 三件的 `access` 都是 `venue`（核心施工 O-31 前加的访问类别，2026-10-10 核心定；施工时头一稿是 `read`，见施工单「验收结果」） | 场所会话没人能确认：`outbound`、`network` 在工作区一级要问人，群里、私聊里一律被拒，三件就用不了；`read` 虽然放行，可「不碰这台机器、不出 Miyu」说的不是它们（撤回、禁言在平台上留下后果），以后放进本机的会话也不会被拦。`venue` 只在场所会话里放行、本机的会话拒绝，谁能叫、能动谁是桥的义务 | `read`（头一稿）；`outbound`（群里用不了） |
| 178 | 读的一头把这三件的 `tool.call` 照推送交给跟核心的那一头，那一头先收这个会话留着的推送、定了做不做；做的另起任务（`chores`）调 NapCat、写回应 | 投影、群成员的缓存、机器人号的连接都在那一头手上；调 NapCat 要等，放进任务那一头不等（同贴表情）。那一头手上等着核心回应时它先留着，核心那一头照先后办请求，回合只多等这一会儿 | 读的一头当场答（拿不到投影）；那一头自己等 NapCat |
| 179 | 叫她做的那条：群里照投影的「这一轮她回的那一条」（和出站链的引用同一条），发的人和叫的人对不上的当没有；私聊照最近一条推来的人说的话。叫的人照 `by.id`，私聊里终端管理员记成本人的照 `by.via`（施工时碰到：私聊里他的 `by` 是 `person`，没有 `id`） | 和核心记 `by` 一个取法，`by` 只说是谁、不说是哪一条；对不上时宁可不做，免得 A 的身份配上 B 的引用。私聊每一条都是对方说的、排着的会被她一起看到，最近一条就是她这时在回的；不另记投影 | 私聊也建投影（只为一个引用） |
| 180 | 私聊的撤回不分是不是她的，交 NapCat，不让的照原话回 | 私聊不记 `venue.delivered`（「出站队列」第 4 条），桥认不出哪些是她的；QQ 只让撤自己发的、两分钟以内的，别的它本来就不让 | 私聊另记她发过的编号 |
| 181 | 禁言的保护（终端管理员、白名单成员、群主、群管理员）只管秒数大于 0 的；解禁谁都解 | 解禁不伤人：白名单成员被 QQ 的管理员禁了，终端管理员叫她解，不该被挡；QQ 本来也禁不了群主 | 解禁也挡 |
| 182 | 禁言的时长照 `1d 2h 30m 5s` 写，0 的一段不写 | 18 第十一节：写明换算成多久，让她看出单位错了（旧版的教训：模型把秒当分钟）；字母单位不用另放一份给模型看的字 | 写成英文的词（又是一份字）；只写秒数 |
| 183 | 终端管理员照核心的 `venue.binding` 认（叫的人、禁言的目标都是），问到的按号记 `binding_seconds`（出厂 60 秒，`bridge.json`）；问不到的这一次照投影（他在这个群说过的话带 `account`）兜底 | 对应表在核心那边（同第 145 条）；只看投影的话，他没在这个群说过话的认不出、禁得了（头一稿的风险，核心随后加了 `venue.binding`）。记一阵：一次禁言要问好几个人，同一个人一会儿又被提到，不用每次问；对应表很少改，一分钟的延迟可以接受 | 只看投影（头一稿）；每次都问；记到桥重启 |
| 184 | 群成员的身份记在名字的缓存旁边，同一个时限；禁言问身份回了成功、没有 `role` 的当普通成员；问不成的照 NapCat 没成的回（`failed`、`unreachable`、`unanswered`） | 群消息的 `sender.role` 每条都带，记下就够；NapCat 的 `get_group_member_info` 照说都带 `role`，它自己也不让禁群主 | 不缓存、每次都问；没有 `role` 的当动不得 |
| 185 | 结果里的人（`who`）照群成员缓存里的名字，没有的、私聊写号 | 她转告时说名字；拿不到名字的不为它再问一次 NapCat | 一律写号；没名字的再问 |
| 186 | 三件的说明各一句；`mute` 的参数叫 `seconds`、说明只写「0 是解禁、最多 2592000」，不写 JSON Schema 的 `minimum`、`maximum` | 名字看得出单位；0 是解禁看不出。十九件一起量：带 `minimum`、`maximum` 和「0 unmutes.」87 个 token，只写 `maximum` 81，写进说明 80，什么都不写 65（不知道怎么解禁） | 照 `minimum`、`maximum` 写 |
| 187 | 测试：她照台词说的替身多一种「说一句、接着调一件工具、参数照给的」（`Line::uses`）；群消息的帧能写发的人的身份（`group_frame_as`）；假 NapCat 问群成员照给的身份回（`NapCat::ranked`），`set_group_ban`、`group_poke`、`friend_poke` 回成了、交出来给测试看、不占发出去的编号，撤回编号是 `UNRECALLABLE` 的回失败 | 要真核心、真桥里调这三件，看 NapCat 收到的动作和参数 | 另写一个假 NapCat |

**施工时定的**（O-32，2026-10-11；施工单「要定的」三条照推荐定：补发订阅补来的、这一回合没入队的、说的时刻在 `queue_expire_seconds` 以内的，照同一回合的 `queued` 的正文认没入队，机器人号照最近一条人话的命令编号认；核心的 `venue.sessions` 形状 2026-10-11 和核心对过，我们写、核心审）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 188 | 核心加 `venue.sessions`（单独一个提交，核心审，`venues.md`「列场所会话」）：系统账号名下的场所会话，一个场所列最新的一个；这个场所最新的会话在别的账号名下的（属主换过）不列 | 桥起来时要知道名下有哪些会话；核心不解读场所编号、认不出私聊的对方现在该归谁，照各个账号名下谁的最新认 | 桥自己另记一份名下的会话（多一份要守的账）；核心解读私聊的对方（核心不认识 QQ） |
| 189 | 起来时先 `venue.sessions`：群的从头订阅、记进「场所 → 会话」（下一条不再问 `venue.session`）；私聊照第 7 条认：白名单成员的接，终端管理员的（核心列出来的他在 QQ 的私聊，问 `venue.binding` 认）接，陌生人的、从白名单里删了的不接；接的从头订阅一次，「场所 → 会话」不记，下一条照第 7 条再找 | 群的会话一直归系统账号，列出来的就是 `venue.session` 会找到的；私聊照私聊的办法：白名单、对应表改了，下一条照新的找。终端管理员的私聊最常用，重启以后照样接得上（2026-10-11 核心审时定：核心也列它）；`venue.sessions` 只给编号和场所，是不是终端管理员照现成的 `venue.binding` 问 | 私聊照旧不写 `after`（认不出机器人号，接着说的、补发的都发不出去，这一步的目的落空）；私聊起来时也问一遍 `venue.session`（对方后来写进对应表、还没来过一句的，会替他造一个会话）；`venue.sessions` 多给属主（核心只给两格） |
| 190 | 机器人号照日志里最近一条人说的话的命令编号认，场所照日志第一条 `session.created`；认不出的记一行，等那个场所来一条消息 | 日志里有，不另存（施工单「要定的」第 3 条） | 另存一份「会话 → 机器人号」；挑一个连着的号（几个号时会发错） |
| 191 | 补发先照常过出站链（`sent` 是同一回合入队了的正文），拆出来的段同一回合入队过的去掉，留下的照常入队；第一段去掉了的，后面的不带引用、@ | 当时被出站链丢了的（重复、漏了内心话）本来就没入队，再过一遍照样丢；一句拆成几段的，整句和入队的段比不上，按段比（施工单「要定的」第 2 条） | 只照出站链去重（拆了段的会重发）；照 `venue.delivered` 认（私聊不记它，没发成的也会再发） |
| 192 | 掉了队再订阅补来的，照同一个规矩补发 | 都是订阅补来的、桥没见过的她的话 | 掉了队的照旧不补（期限以内的话白丢） |
| 193 | 起来时订阅完了才办 NapCat 那头来的（在通道里排着） | 投影先照日志建好再判下一条；补发的排在新说的前面 | 先办消息、订阅另起任务（投影没建好就判、补发和新话交错） |
| 194 | 测试：测试当核心跑 `serve` 的答 `venue.sessions` 一个都没有（`Served::listed`），核心的替身也这样答（原来只答握手）；她照台词说的群、私聊停了再起照 `cli stop`、`start`、`restart` | 桥等到这个回应才往下办，推来的配置也排在后面 | 起来时不等回应（订阅要回应的 `upto`，等的那一会儿本来就短） |

**施工时定的**（O-33，2026-10-11；项目主人定的四条和施工单「要定的」四条见「平台工具（二）」开头；施工中主会话定的五样同上）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 195 | NapCat 的取法照主线源码核过：段里有 `file_size`（NT 给的是字），没有时长；`get_image`、`get_file` 是同一段代码，先下到 NapCat 那台机器上，回 `url`、`file`、`file_name`，`base64` 只在开了 `enableLocalFile2Url` 时有；`get_file` 认得群文件的 `file_id`（段转出来时登记过） | 照实填；核心的 `venue.media` 只加 `size`、不加 `duration`（2026-10-11 主会话、核心定：没人填，不为以后写） | `get_group_file_url`（只回地址，要 packet 后端）；照旧 Miyu 先问群文件地址再兜底 |
| 196 | 第几个不分种类、照一条带的东西的先后从 1 数，近况那一行不止一样的每样标 `#n`；`fetch_media` 的 `index` 一个数法 | QQ 里一条带几样的几乎只有图和表情混着，分种类数的话只有 `index` 没有种类就对不上（2026-10-11 主会话定） | 同一种不止一个才标（施工单原来的写法）；`fetch_media` 多一个种类参数（多 token） |
| 197 | 冲她来的那条照「冲她来」在交 `session.send` 时取，不等判下来；判下来只记下的，图在 blob 里、她看不到 | 群消息先记下再判，记下以后加不了块（2026-10-11 主会话定） | 判下来才取（得另加核心的方法补块）；每条都取（旁听的白费流量） |
| 198 | `fetch_media` 每次 `get_msg` 现认段，不记在内存里；不是这个群的当没有 | 桥重启了也认得；编号是她给的，不能拿去看别的群（往坏里测） | 内存里记「编号 → 带的东西」（重启就丢）；不查群 |
| 199 | 不设大小上限：整个读进内存再写（施工 I-23 起只管视频、文件；图最多 20 MB，2026-10-22 项目主人定） | 项目主人定；她要的才取，一轮最多 4 次 | 边下边写（`miyu-http` 的 GET 是读完再交，要另写一条流式的） |
| 200 | 桥依赖工作区的 `miyu-http`（第 3 层，带的 reqwest 仓库里已有、许可证查过）和 `base64`（同核心用的那一份），不算新加第三方依赖（2026-10-11 主会话定） | 下地址要 HTTP 客户端；解 NapCat 的 base64、`blob.write` 分块上传要 base64 | 只读本机路径和 base64（Docker 里的 NapCat 取不到）；上传写临时文件再 `blob.put {path}`（NapCat 的 base64 就解不了） |
| 201 | `qq-files/` 不清；工作区的路径照 `tool.call` 的 `cwd`，`~` 桥自己换 | 她要的才下，不多，以后再看；`venue.session` 的回应里没有工作目录，`tool.call` 每次带这一轮的 | 定时清（这一步没有要清的量）；问核心要工作区 |
| 202 | 名字：带进请求的图、`fetch_media` 交回的图叫 `msg-<编号>-<第几个>`；文件 `<编号>-<第几个>-<名字>` | 图片块带名字她分得清是哪一条的第几样（驱动把名字写在图前后的标签里）；文件名带编号不撞 | 照 NapCat 的文件名（一串哈希，她认不出是哪条） |
| 203 | 测试：假 NapCat 照放进去的答 `get_msg`、`get_image`、`get_file`（`stock_message`、`stock_file`，没放的回失败），问过的记下；简单的那个假 NapCat（`napcat.rs`）这三个一律回失败、不交出去 | 测得到 url、base64、失败几条路；原来的私聊测试（只有图的不送）照旧成立：取不到图、没有字的不送 | 起一个真的 NapCat |
| 204 | `fetch_media` 存下视频、文件以后答相对工作区的路径（`qq-files/<名字>`，用 `/` 隔开），不答落到的真实路径 | 她 `read` 照工作区解析相对路径，Windows 上 `/` 也认；真实路径在 Windows 上带 `\\?\` 前缀，反斜杠进模板还要转义，给她看的字三个平台就不一样了（CI 的 Windows 撞出来的，2026-10-11）；相对的也更短 | 答真实路径 |

**施工时定的**（测试：正向的等待放到六十秒，2026-10-11，核心报的偶发红）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 205 | 测试夹具里正向的等待（`support::within`：等一件事发生，等不到判失败）最多等六十秒（`group::WAIT`），原来十秒；反向的等待（断言什么都没发生）照旧短 | 仓库的规矩（核心的 test-waits 补，endpoint、session 的夹具都是六十秒）；`followed` 那条要真重启核心两次，整套测试一起跑、机器压满时冷启动加桥重连超过十秒，偶发红过一次；平常一下就到，放长不拖慢 | 只给那一条放长；改成重试 |

**施工时定的**（O-34，2026-10-11；施工单「要定的」三条照推荐定：一个转发放 20 条、套两层、转发里的图和文件只写记号；核心那一半的写法 2026-10-11 核心审形状时定，见 `kernel/request.md`「合并转发」）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 206 | NapCat 的写法：`forward` 段是 `data.id`（这条消息的编号），开了解析合并转发的另带 `data.content`（里面的消息，套在里面的也内联）；`get_forward_msg {id}` 回 `{messages: [...]}`，每条是一条完整的消息（`sender` 的 `user_id`、`nickname`、`card`，`message` 段数组，`time`）；也认发合并转发那种 `{type: "node", data: {user_id, nickname, content}}` | 照 NapCat 主线源码核过（`GetForwardMsg.ts`、`api/msg.ts` 的 `multiForwardMsgElement`）：内层的转发 `get_forward_msg` 取不到（源码说「为内层消息」），所以内联的先用；旧 Miyu、MaiBot 适配器几处位置都试，`node` 写法是它们见过的 | 只认一种写法；内层的也调 `get_forward_msg` |
| 207 | 找到会话才展开（同冲她来的那条的图，O-33）；跟核心的那一头等着取完再交 | 陌生人的私聊不接，不该为它调 NapCat；交的时候就要有 `forwards`，事件记下了不再改 | 先记下、展开了再补一条事件 |
| 208 | 一条消息里有一个转发调不成（没连着、失败、等不到、回的不是消息的数组），后面要调的不再调，只留占位（`why=skipped`） | 同第 59 条：跟核心的那一头一条条照先后办，NapCat 一卡，一条四个转发就要等四个时限 | 每个都调 |
| 209 | 桥照核心的整条上限（100 条、名字和正文 16 KiB）一条条放，放不下的算进 `more`；一条都放不进的转发不交 | 超了核心整条 `bad_params`、什么都不记，这条消息就丢了；桥的限额（4 个、每个 20 条、套两层）合起来能超过 100 条 | 超了就整个不交 `forwards`；把桥的限额压到合起来不超 |
| 210 | 转发里一条的名字照 `sender` 的群名片、昵称，没有的照节点自己的；都没有的写号，号也没有的这一条不放、算进 `more` | 核心要名字不空；号是平台给的、认得出是谁 | 写一个「未知」之类的字（给模型看的字，要登记）；整个转发不交 |
| 211 | 转发里的 @：群里照群成员的缓存写名字，不另问 NapCat；缓存里没有的、私聊里的写号 | 一个转发 20 条、每条都可能 @，照第 5 条去问，一条消息要等很多个时限 | 照第 5 条问 NapCat；写 `[@]` |
| 212 | 私聊的正文照旧只取 `text` 段，每个转发空一格接一个占位 `[forward]` | QQ 的合并转发是单独的一条，不和字混着发，接在后面不错位；O-34 以前造的会话只看得到这个占位，同群里；照段的先后拼会把 `[card]` 这些也带进私聊，那是另一回事 | 私聊正文照段的先后拼 |
| 213 | 「一条消息最多 4 个转发」对转发里的一条也一样算：每条里最多展开 4 个 | 一条（节点）就是一条消息，规矩一样，少一个数 | 里层另设一个数 |
| 214 | 转发里没字、也没带东西的一条照放，核心写 `名字:` | 她看得出有人说了一条看不懂的（卡片以外的段，戳一戳这些），不另判 | 不放、算进 `more` |

**施工时定的**（O-35，2026-10-11；照 O-33 项目主人定的做法补私聊，核心那一半的形状 2026-10-11 核心审过，见 `kernel/request.md`「群里的一行」私聊那一条）：

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 215 | 私聊里没有字、带了东西的（只有文件、表情、语音、取不到的图）照送；正文空、没带东西、图一张都没取到的照旧不送。改了第 67 条私聊那一半 | O-35 起核心照 `media` 写出 `[msg=…]` 和记号，她看得到、能 `fetch_media`；以前只发个文件过来她什么都不知道。O-35 以前造的私聊会话照 O-13 补写记号，也不是空的 | 照旧不送（只有字或取到了图才送，文件她永远看不到） |
| 216 | 当原图交进来的照这一条自己的图里交上了的第几个记 `shown`（`pictures` 交回第几个）；引用的那一条的不记；只给私聊填 | 核心照 `shown` 跳过、编号连着数，和 `fetch_media` 的 `index` 对得上；引用的那一条不在 `media` 里；群里那条的重复这一步不动（施工单） | 群里也填（2026-10-11 实测不会多取，不做，见「平台工具（二）」第 3 条） |
| 217 | 核对归属照 `get_msg` 回的 `message_type`、`group_id`、`user_id`（号写成字也认）：私聊要 `private` 加这个人的号 | NapCat 的 `get_msg` 回的就是 OneBot 的消息事件，这几格一定有；只看 `user_id` 会认下这个人在群里说的 | 只看 `user_id`；再查 `sender.user_id`（和 `user_id` 是同一个号，多一处不多什么） |
| 218 | 私聊里一轮取几次照推来的事件里最新的回合编号数，记在同一张表（`fetches`）里，换了回合清零 | 私聊没有投影，也不该为它另起一份状态；她调 `fetch_media` 以前那一轮的事件已经推到了（先收留着的推送） | 不限次数；照「最近一条人说的话」数 |

**施工时定的**（O-37，2026-10-11；回放的数和项目主人定的三条见设计 18 Q4「2026-10-11 回放」，施工单 `O-37-回放校准.md`）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 219 | 判不了照回只看主触发是不是冲她来（合起来的条件的 `primary`，顶替重判的几条一起）；判不了的指问了没问出结论的四种（排队等不到、等不到回答、核心拒了、读不出）；额度满了没问的（`rate_full`）走不到这里：结论早就是只记下，冲她来的终端管理员、白名单成员不过判官 | 项目主人定的是「冲她来的照回」，主触发本来就是归类用的那一个；看排在第一个的条件会把「刚说过话、后来补了一句 @ 她」的重判漏掉 | 看这一条自己成立的条件；额度满了的也照回（进站链已经把别人挡下了，没有要照回的） |
| 220 | 判断里不加格：`outcome` 是 `reply`、`judge` 里是 `unjudged`、没有 `score`，就是判不了照回 | 现有的三格合起来只有这一种意思，看日志的一眼分得出；少一格，读判断的投影（`projection.rs` 认 `outcome: reply`）不用改 | 加一格 `fallback: true` |
| 221 | 占位照「正文的一段字正好是 `[forward]`、`[card]`」认（`Segments::wordless`），空白的段也算没有字，@ 算字 | 桥写占位时是单独一段，照段认最省；人自己打的一段字正好是 `[card]` 的分不开，很少见，算错了只是少问一次判官 | 加一种 `Piece::Placeholder`（拼正文的三处跟着改）；照拼好的正文去掉方括号认（人打的 `[笑]` 也会被去掉） |
| 222 | 只改刚说过话：抽样、`every-message` 照旧看 `media_only`（正文空白、带了东西），只有占位的照旧抽样、照旧开一轮；续聊不看有没有字 | 项目主人定的是「不算刚说过话」；只有转发的那条有内容可看（O-34 展开了），`every-message` 本来就该回；续聊是她刚回的那个人接着发，发个图也是在接她的话 | `media_only` 也把只有占位的算进去 |

**施工时定的**（O-36，2026-10-11；施工单 `O-36-群里的支线.md`「要拍板的」六条照推荐定，见「群里怎么叫她」开头；核心那一半的形状见 `session/fork.md`）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 223 | 判下来要回的一律照 `dispatch` 分派，`parallel` 照场所规则，没设的是 0；第 74 条作废 | 18 第八节；只有主线时三种结论做的是同一件事，有了支线就不一样了 | 照旧不调 |
| 224 | 每条线（主线、每条支线）的这一轮、并进来的几条、这一轮入队了的各一份（`projection/track.rs`），照 `(line, turn)` 认；投影多记主线自己的会话编号，`venue.delivered`、`queued` 的 `line` 是它的才是主线的 | 支线的回合编号照子会话自己的序号数，会和主线的撞上：贴表情、去重、她的最后一段、判过要回的都会串线 | 回合编号加前缀；照 `line` 另开一份投影 |
| 225 | 抄进支线用的人话在推来时当场写成 `session.send` 的参数留着，只留比主线在跑的这一轮的开始、各条支线的分叉点里最早的那一个晚的 | 分叉只抄分叉点以后的，并进支线只抄那条支线分叉点以后的；分叉点不会早于主线在跑的这一轮的开始（闲着的分叉点是最后一条）。日志推来的先后就是序号的先后，留不留照推来那一刻的投影算得准 | 人话全留（内存跟着日志长）；分叉时再读日志 |
| 226 | 事实一条一块：主线开轮带每条支线在回的每一条（还没开轮的照分派给它的），分叉带主线这一轮在回的每一条（触发、并进来的）；没有平台编号的不带 | 18「要守的三条」第 2 条「每条一句」；她在近况里认 `msg=`，没有编号的她对不上是哪一条 | 只带她回的那一条（并进来的几条她也在回） |
| 227 | 分叉被拒的照 `Queue` 办；订阅不上、开轮被拒的支线当场从投影里去掉、退订 | 开不了轮的支线核心不会封存，留在 `Lines` 里会一直占着位置；磁盘上留一个空的子会话（施工单风险第 3 条） | 照旧留着等封存 |
| 228 | 抄、`respond` 回 `session_sealed` 的：先收留着的推送，再分派一次，只重来一次 | 支线刚好在这一刻封存了：封存的推送已经到了，收进来支线就去掉了，再分派就走对的路（主线闲着的该开一轮、带事实） | 当场改并进主线 |
| 229 | 退信先 `session.note` 支线，回 `session_sealed` 的改记主线，同一个命令编号 | 照核心的回答办，不另记哪条支线封没封（封存了投影里就去掉了，认不出它是谁的支线）；命令编号各会话各记，不撞 | 先看投影里支线还在不在 |
| 230 | 补发（O-32）照入队的 `line` 认：别的线的入队不算主线这一回合的，没写 `line` 的照这个会话 | 支线的回合编号会撞上主线的，同一回合一样的正文会被当成发过了 | 照旧只看 `turn` |
| 231 | 平台工具、`fetch_media` 照 `tool.call` 的 `session` 认线：是支线的，照各群投影里的支线找到主线，拿主线的投影、发到哪、群成员的缓存；叫她做的那条、一轮取了几次照那条支线 | 投影里本来就记着支线，不另记一张「支线 → 主线」的表，免得两处一起维护 | 另记一张表 |
| 232 | 支线推来的不标「补来的」，她在支线说的都照常发 | 分叉以后才订阅，补来的只有子会话的 `session.created`；桥重启不找回支线，没有要补发的 | 照主线那样照订阅回应的 `upto` 标 |
| 233 | 事实的写法：`<another-line>Another line is already replying to msg={msg}. You are replying to msg={aim}.</another-line>`，带行尾换行（施工单「要拍板的」第 4 条的候选 b）；一条一块，几块各自带一遍 `aim` | 2026-10-11 照真跑抓下来的支线第一次请求（真实的外壳、位置、人格和工具面）换那一块，`kimi-k3`、`deepseek-v4.1-flash` 各 15 次：b 重复回 A 0/30、`skip` 0/30、回 B 30/30；原句 a 重复回 A 4/30、`skip` 1/30；不带外壳的原句 2/30、`skip` 1/30（`docs/ledger.md` 那一格） | 原句（候选 a）；不带外壳；几块合成一句 |
| 234 | 私聊挪进 `route/private.rs`、一条线的那一份挪进 `projection/track.rs` | `route.rs`、`projection.rs` 贴着 500 行的上限（施工单风险第 4 条） | 压注释 |
| 235 | 测试里认「换了一个桥」不比进程号：换桥（`restart`、`stop` 再 `start`、杀进程等核心拉起）以前，调用处先 `support::spawning::forget_status`（等状态文件里 NapCat 显示没连着或文件不在，再删）；`bridge_up(root, listen)` 等「`extension.status` 说在跑、状态文件在、里头的进程号是核心说的那个」（纯函数 `is_up`，`tests/replaced_bridge.rs` 守着）。原来的 `before` 参数去掉 | Windows 回收进程号快，新桥拿到和停掉的同一个号（CI run 1840，`followed` 那条等了六十秒）；桥的状态文件变了才写，新桥的内容（同号、同端口、NapCat 没连着）和旧的一模一样时不重写，光比号、光看文件都认不出。先清掉旧的，文件在就一定是新桥写的 | 改桥的写法让它每次启动都重写、或在状态文件里加启动序号：为了测试迁就产品，「变了才写」本身是对的；比核心那一项的启动时刻：核心的 `extension.status` 没有这一格，为测试加字段不值 |

**施工时定的**（O-32 补，2026-10-12；施工单 `O-32-补-重启那一刻不丢话.md`，主会话派的，技术细节照推荐定）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 236 | 补来的那一段还在（订阅回应到了、`resend` 跑完以前）推来的她的话，序号大于 `upto` 的也交给补来的那一段（这一轮不说话了的除外），`resend` 认出发到哪以后照先后发、照同一回合入队了的去重；只有补来的才收进补来的那一段认场所、机器人号、入队了的，私聊才补回 `Spoken`。没有发到哪的记 `WARN reply dropped why=unknown_peer`，不悄悄丢 | 核心带 `after` 订阅时回应以前就可能推来序号大于 `upto` 的（`relay` 先放已经到了的推送）；起来时列出来的会话要等补完了照日志认发到哪，这时照常发就悄悄丢了（压满机器时 `followed` 那条约 5% 红）。补发那条路本来就照先后、去重、期限办，新推来的是此刻说的，在期限以内；找到会话时已经知道发到哪的也走它，结果一样 | `gather` 只收序号不大于 `upto` 的、其余留在 `held` 等补完了照常办（要按序号挑、又要保住先后，代码多）；照常发时没有发到哪先攒着（多一份要守的账） |
| 237 | 测试当核心自己答桥起来时的几问：`served_listening` 跑 `serve` 等端口听上、不答 `venue.sessions`，`Served::asked(method)` 等到桥发的那一种请求，测试照核心的样子回；`served_with` 是它加上 `listed` | 订阅回应前先推新事件这种先后，真核心造不准（要碰时机）；测试当核心能一条条照写 | 起真核心再压时机（偶发，不能当先红的测试） |

**施工时定的**（O-38，2026-10-12；施工单 `O-38-不说话就结束这一轮.md`，主会话派的，技术细节照推荐定；核心那一半是 4-14）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 238 | 桥答 `skip_reply` 一律带 `end_turn: true`；结束以后核心接着开的下一轮（并进来的、排着的触发）照常发 | 真跑里调了不结束：kimi-k3 一轮连调 7 次，次次一个请求；这一轮里又 @ 她的那条并进来，她的回答在同一轮里被「调过的不发」吞掉。结束这一轮两件都没了：不再请求，又叫她的走新的一轮、回合编号新的 | 桥收到第一次调用以后自己叫核心停这一轮（`/stop`）：会把并进来的一起停掉，人照样被晾着 |
| 239 | `skipped.txt` 改成 `Skipped: nothing in this reply was sent.`（14 → 11 token） | 这一轮到这里就结束了，这一句只在以后的轮次照历史看到；原来的「这一轮写的都不会发出去」说的是将来、说的是「这一轮」，放在历史里看着像在说正在跑的那一轮；她同一条回复里的字确实没发，之前几步发出去的照旧，「这一条回复」说得准 | 不改（多 3 个 token，意思放在历史里会读偏）；写明「这一轮结束了」（15，紧接着就是下一轮的话，不用说） |
| 240 | `quiet.rs` 不改：照旧照回复里的调用块认、照 `(会话, 回合)` 记、`turn.ended` 清 | 正常时调了以后这一轮只剩这一条回复；桥停着、调用出错时 `end_turn` 核心不认、照旧接着请求，以后说的还得吞；新的一轮回合编号不同，本来就不会误吞 | 收到 `end_turn` 的结果就清掉（调用没成的那一轮以后说的会发出去） |

**施工时定的**（O-39，2026-10-13；施工单 `O-39-私聊带关于你.md`，主会话派的，技术细节照推荐定；核心那一半是 P-9）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 241 | 不是白名单成员的私聊问 `venue.session` 一律带 `profile: true`；白名单成员的私聊、群不写这一格（不写，不是写 `false`）；已有的会话照快照不变，只影响新造的 | 桥问以前认不出这个人是不是终端管理员（同第 145 条），核心照会话的属主挑，属主是管理员本人的才带，陌生人的会话本来就不接，多写没有害处；白名单成员的会话归系统账号、群聊不进（2026-10-13 项目主人定），配置里只有管理员的个人设置，写了也不带；不写和以前的请求一个字节不差，协议上本来就「不写是假」，少一格省字节；核心只在新造时看这一格，改了个人设置要新会话才生效，和本机开的一样 | 先问核心「这是不是管理员」再写（多一次往返，第 145 条同理）；不带的写 `profile: false`（多一格、请求变了）；白名单成员的私聊、群也写（核心不带，写了没用）
| 242 | 被拒的那一句照旧撤（O-47） | 是错误提示，不该留在群里；`im.recall_receipts` 只管成了的回执 | 被拒的也照名单 |
| 243 | 旧日志里的 `queued {kind: notice}` 照收、不算什么；投影不再记提示过的时刻（O-47） | 提示不发了，限流满了一律只记下，提示过没有不再影响什么 | 删掉旧事件（日志只追加） |
| 244 | 听不听得到被拒的那一句：`managers` 的照 `as.role`；终端管理员先看私聊（接进来、对方不在白名单里的只会是他），再问 `venue.binding`（记 `binding_seconds`），群里问不到的照他在这个群说过的话带不带 `account`（O-47） | 私聊里陌生人进不来；不是系统账号起的桥问 `venue.binding` 回 `no_system_account`，私聊也认得出；群里的兜底同禁言（「平台工具（一）」第 3 条） | 每次都问核心；只认 `managers` |
| 245 | 她给的撤回编号先 `get_msg` 核对在不在这个会话里，不在的答 `not-found`；没给的照引用撤、不核对（O-48） | 编号是数字，群里的人打得出别的群的编号让她撤；这是认目标，不是替她判断谁能撤。引用的那一条本来就在这个会话里 | 不核对，全交给 QQ |
| 246 | 禁言给的号结果里照群成员缓存写名字，没说过话的写号（O-48） | 同第 185 条；查群成员随后面的步子 | 先问 `get_group_member_info` 拿名字（多一次调用，只为结果好看） |

**施工时定的**（I-238，2026-11-14；核心 QT-1 定了格的形状和渲染，主会话定「有引用就取」）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 247 | 群里有引用就取，在不在她那里交核心判 | 桥看不到她的有效历史（压缩、清空、换新会话都会让那一条不在了）；核心只看这一条以前的日志判，同一份日志每次渲染一样 | 桥照自己的聊天记录库判在不在、在的不取（库里有的不等于她的日志里有） |
| 248 | 取回来的不是这个群的不写 | 引用段的编号照说是 QQ 给的，但 `get_msg` 照编号能取到别的群、私聊的消息；别的群的话不能往这个群带（同第 245 条撤回的核对） | 不核对 |
| 249 | 引用的那一条带的东西不编号；转发先放、它后放 | `fetch_media` 照这条消息的 `msg` 和编号取，数的是这一条和它的转发，给引用的那一条编号会取错；转发是这一条自己的内容，整条上限先给它 | 接着编号、让 `fetch_media` 另认引用的那一条 |

**施工时定的**（I-245，2026-11-16；项目主人定私聊的引用也带原文，核心 QT-2）

| # | 定了什么 | 为什么 | 没选 |
|---|---|---|---|
| 250 | 私聊取回来的，要是私聊、发的人是对方或者机器人号自己才写 | 私聊里引用最多的是她自己说的那一条；`get_msg` 照编号能取到别的私聊、群里的，别处的话不往这里带（同第 248 条） | 只认对方说的（她自己说的那一条就带不上）；照 `target_id` 核对（NapCat 私聊的 `get_msg` 带不带它没核实） |
| 251 | 引用的那一条带的东西照那一条自己的编号数，取代第 249 条的不编号 | 不编号她只看到「图」的记号，没被叫到时看不了也取不了；照那一条自己的 `msg` 数，`fetch_media` 本来就这么取，不用另认（项目主人定「编号，能自己取」） | 照旧不编号；接着这条消息的编号数（`fetch_media` 会取错） |

**头像和群成员**（O-54，2026-10-17 项目主人定：取头像要做，功能简单，取一个人、一个群的头像、返回文件路径，她自己选择看图还是别的；查群成员配 @ 指定的人、给号禁言）：两件工具（`core/route/lookup.rs`），照「提供者和不说话」那条路登记，读的一头交给跟核心的那一头答（同 `fetch_media`）。不占编号的几段同「提供者和不说话」。

1. **登记**：

   | 工具 | 参数 | `venues` | `access` | 做什么 |
   |---|---|---|---|---|
   | `avatar` | `user`（QQ 号）、`group`（群号），都可不写 | `private`、`group` | `venue` | 照 `bridge.json` 的 `avatar_user_url`、`avatar_group_url`（`{id}` 换成号，出厂是 QQ 的头像地址）下下来，存进这个会话的工作区 `qq-files/avatar-qq-<号>.<扩展名>`、`avatar-group-<号>.<…>`（扩展名照开头几个字节认：PNG、GIF、WebP，别的当 JPEG），答 `saved {path}`（相对工作区，同 `fetch_media`） |
   | `members` | `query`（名字的一部分），可不写 | `group` | `read` | `get_group_member_list {group_id}`，`query` 写了的只留名字（群名片，空的照昵称，洗过）或号含着它的、不分大小写，最多列 `bridge.json` 的 `members_shown`（出厂 30）个，答 `members {shown, total, list}`：`list` 一个一段 `<号> <名字> (<身份>)`，`; ` 隔开；一个都没有的答 `no-members` |

2. **`avatar` 要谁的**：写了 `user` 的那个人，写了 `group` 的那个群；两个都没写的取叫她的人（`tool.call` 的 `by.id`，私聊里是对方）；两个都写了、写错的、不知道叫她的是谁的答 `no-target`。下不下来的答 `unfetched {detail}`，存不进的 `not-saved {detail}`（同 `fetch_media`）。
3. **`members` 的**没连着、NapCat 回失败、等不到照「平台工具（一）」第 5 条那几句答。私聊里调到的（照说不会：`venues` 不给）照不认识的工具答。
4. **记**：成了一行 `INFO platform tool done venue=… tool=…`，没成的 `WARN platform tool failed venue=… tool=… why=…`，认不出人的 `INFO platform tool refused …`。

**守着它的**：`tests/lookup.rs`（真核心拉起真桥、假 NapCat、她照台词调工具，测试的资源目录把头像地址指到本机的假 HTTP 服务器）：取 40001 的头像存成 `qq-files/avatar-qq-40001.png`、内容是那张图；没写人取终端管理员的；服务器收到的两次路径对。列群成员一行九个、身份照群主；`query` 是「群主」只列一个；找不到的答 `no-members`。`src/core/route/lookup/tests.rs`：要谁的、地址和文件名、扩展名、成员怎么筛怎么列。

**主动发消息**（O-56，2026-10-17 项目主人定：她的好友、她在的群她都能发，这是拟人的一种设计；发出去的话在对方那个场所的会话里记一块提示，对方回复时她知道是自己先找的人；别的包能以她的名义发）：工具 `chat_send` 和给别的包调的方法 `chat.send` 走同一条路（`core/route/outreach.rs`）。不占编号的几段同「提供者和不说话」。

1. **登记**：`chat_send {user?, group?, text}`：`user`（好友的 QQ 号）、`group`（群号）写正好一个，`text` 必填；`venues` 是 `local`、`private`、`group`（I-40，2026-10-26 项目主人定：终端、网页里叫她给 QQ 上的人发；核心照对外发消息判，完全放开的放行、工作区的问人、没人能确认的拒），`access` 是 `venue`。本机的会话桥认不得，调用照驱动的 `ToolSet::local` 办：读出发给谁、发什么，经连着的号里最小的那一个发（同 `chat.send` 没写 `bot`；平台照这件工具是哪个驱动交的，I-70 中上：原来 I-70 上照参数的 `platform`，挂几个平台时 `chat_send` 不写平台就发不出去），别的工具照旧答 `unreachable`。`chat.send` 写进清单 `[export]`，参数同上另可写 `bot`。
2. **认参数**：号是不为 0 的整数（写成字的也认），或者合 `Id` 写法的字（I-79：别的平台的号是字、Telegram 的群号是负数；QQ 号写错了照 NapCat 的原话回），`text` 去掉首尾空白不空、不超过 4000 个字符；写错的工具答 `no-target`、方法拒 `bad_params`。发不发、发给谁由她（调的包）定，桥不挡：不是好友、不在群里的照 NapCat 的原话回。
3. **发**：照对方那个场所套出来的规则过出站链（清理、去末尾句号；不引用、不 @，同私聊）、照它的 `split_chars` 拆好，一段一条经机器人号调 `send_group_msg`、`send_private_msg`：工具照叫她的那个会话收进的那个号，别的包写了 `bot` 照它，都没有的、没连着的照同一个平台连着的号里最小的那一个（I-70 上：只退回同一个平台的，不跨平台；平台照对方场所、会话，别的包调的照 `platform`，`extending.md`）；一个都没连着的工具答 `unreachable`、方法拒 `not_connected`。不走出站队列：一段段等 NapCat 回，有一段没成的停下（前面发成了的不撤），工具照「平台工具（一）」第 5 条那几句答，方法拒同样的原因。
4. **记**：对方的场所会话找得到的（群照群消息的办法找，没有的造；终端管理员、白名单成员的私聊），都发成了以后经核心的 `session.note` 给它记一块 `reached` 事实（模板 `im/data/facts/reached.txt`，字段 `text`：她那句话的开头 30 个字符，给模型看的字，登记在 `docs/ledger.md`）。陌生人的私聊没有会话，不记。
5. **发到她正在回的这个会话**（施工 I-293，2026-12-04 项目主人定；撤掉 I-283 照回复办的那一手）：群、私聊里调 `chat_send` 发到的正是这个会话的（终端里的不算）不发，答 `send-here`（`tool-results/send-here.txt`：这是当前聊天，直接回，引用照样有效），不记 `reached`。12-02 起主群她每轮都先引用、再用这件工具发到本群、再不回复（12-01 正文回复 493 次、主动发 5 次；12-03 正文 0 次、主动发 542 次），正文、出处拆成两条，主线支线各回一次；I-283 照回复办反倒把这个回法固定下来。回放 30 个点各 3 次（她刚发完、下一步），答这一句的 90 次里 89 次改写成正常回复、内容照原样。
6. **答**：工具答 `sent`（`tool-results/sent.txt`）；方法回 `{"sent": <几段>}`。运行日志：成了一行 `INFO platform tool done tool=chat_send`、`INFO export send pieces=…`，没成的 `WARN platform tool failed tool=chat_send why=…`、`INFO export send failed why=…`。

**守着它的**：`tests/outreach.rs`（真核心拉起真桥、假 NapCat、她照台词调 `chat_send`）：发到别的群（「大家晚上好。」发成「大家晚上好」、答 `sent`、那个群的会话记一块 `reached`），发给白名单成员（发私聊、记一块），发给陌生人（照发、不记），两个号都写的答 `no-target`；`tests/outbound.rs` 先引用再发到本群的不发、答 `send-here`，她接着正常回的那一条带她挑的引用、@ 发那一条的人，本群只收到这一条、不记 `reached`（施工 I-293）；头经 `package.call` 调 `chat.send`：发到别的群、回 `{"sent": 1}`、去掉末尾句号，写错的拒 `bad_params`。`src/core/route/outreach/tests.rs`：参数的认法。

**@ 指定的人**（O-55，2026-10-17 项目主人定，照旧版的 `qq_mention_users`：只认确切的 QQ 号、核对是群成员）：一件工具 `mention`（记下的一头在 `core/route/aims.rs`，施工 I-31 和「引用指定的一条」合成一份），照「提供者和不说话」那条路登记，读的一头交给跟核心的那一头答。不占编号的几段同「提供者和不说话」。

1. **登记**：`qq_mention {users?, all?}`，`users` 是 QQ 号的列表，`all` 是布尔值（`@全体成员`，施工 I-350），两者至少给一样；`venues` 只有 `group`，`access` 是 `venue`。
2. **认号**：`users` 认正整数（写成字的也认）以及 `"all"`（不区分大小写，视同 `all: true`），去重、照先后，成员号最多 32 个；两者都没给、类型不对或多了的答 `bad-args`。成员号先看群成员缓存，有没缓存的取一次 `get_group_member_list`（施工 I-17），有不是这个群的成员的整次不记（含 `all`），答 `not-members {who}`（那几个号，`, ` 隔开）。
3. **记下**：都是的按调用所在那条线（主线、支线）记（这一轮的回合编号，号；`all` 排在最前，OneBot 发成 `{"type":"at","data":{"qq":"all"}}`），答 `mentioned {who}`（`all` 与成员名字，`, ` 隔开）。她这条线这一轮的下一句话（过了出站链、拆好的第一段）前面挂这几个 @，重的只写一次，每个 @ 后面隔一个空格；用了就没了。她 @ 了人的这一句不再自动引用、自动 @（I-45，2026-10-27 项目主人报：自动引用的那一条和她 @ 的人对不上），同她挑了引用的（I-31）；两样都挑了的，引用她挑的那一条、@ 她挑的人。换了一轮的、她这一轮没再说话的作废。记在桥的内存里，桥重启就丢。

**守着它的**：`tests/mention.rs`（真核心拉起真桥、假 NapCat、她照台词说）：她 `qq_mention` 小明、小杰（小明写了两次），下一句话前面 @ 这两个、各一次，答 `mentioned`（「小明, 小杰」）；下一轮不带；`qq_mention` 了又不说话（`skip_reply`）的下一轮也不带；有一个号不在群里的整次不记、答 `not-members`；`all: true`、`users: ["all"]` 以及与成员组合时发 `{"type":"at","data":{"qq":"all"}}`，带非成员号时整次不记（施工 I-350）。`tests/frames.rs`：引用、出站链的 @、她指定的几个，重的只写一次。`tests/outbound.rs`：本该自动引用的情形，她 @ 了小林的只 @ 小林、不引用（I-45）。驱动的 `tools/mention/tests.rs`：参数的认法。

**引用指定的一条**（I-31，2026-10-23 项目主人定：以后的 loop 里她要自己决定指向谁；她挑的算，这一句不再自动引用、自动 @）：一件工具 `qq_quote`（驱动的 `tools/quote.rs`，记下的一头同 @ 指定的人，`core/route/aims.rs`），照「提供者和不说话」那条路登记。不占编号的几段同「提供者和不说话」。 她同一轮又用 `qq_mention` @ 了人的，引用只引用、不再顺带 @ 发那一条的人，只 @ 她挑的（施工 I-296，2026-12-04 项目主人：Black Cat 叫她 @ Shorin，发出去成了「@Black Cat @Shorin」）；`tests/outbound.rs` 守着。

**一条消息归哪条线**（施工 I-295，2026-12-04 项目主人定，`core/route/projection/claimed.rs`）：主线忙时分出支线，两边都看得到对方分到的消息，模型有时不守 `<another-line>`。两道代码兜底：① `qq_quote` 要引用的那一条分给了别的线（别的线在跑的一轮在回它、分派给了还没开轮的支线）或者别的线 10 分钟内引用着回过的，不记，答 `quote-elsewhere`（`tool-results/quote-elsewhere.txt`），运行日志 `INFO quote refused elsewhere`；② 她要发的那一句引用的那一条，别的线 10 分钟内已经引用着回过的不发，记 `WARN reply dropped why=answered_elsewhere`；发了的记下是哪条线回的。12-04 17:51 主线回了分给支线的「你有Windows版吗」，两边各回一次。守着它的：`projection/claimed/tests.rs`（分给别的线的、别的线在回的、别的线回过的），`tests/lanes.rs` 支线引用主线在回的那一条被拒、接着照常回自己那条。

1. **登记**：`qq_quote {msg}`，`msg` 是那一条的编号（`[msg=…]`，必填），`venues` 私聊、群都有，`access` 是 `venue`。
2. **核对**：先 `get_msg` 问那一条，在这个会话里的才算（同撤回、贴表情：群的是这个群的，私聊的是对方或她发的）；不在的、NapCat 找不到的答 `not-found`，没回的答 `unanswered`，够不着的答 `unreachable`，编号写错的答 `bad-args`。
3. **记下**：按调用所在那条线记（这一轮的回合编号，那一条的编号），答 `quoted`。她这条线这一轮的下一句话第一段引用那一条，出站链本来要加的引用、@ 都不加（她用 `mention` 指定的照加）；群里引用别人的话时，第一段一起 @ 发那一条的人（I-258，项目主人 11-19：QQ 客户端引用会自动 @，引用必须有艾特，不看智能艾特），引用她自己的、私聊里的不 @，她也 `mention` 了那个人的只 @ 一次；用了就没了，换了一轮的、她这一轮没再说话的作废。记在桥的内存里，桥重启就丢。 她这一轮没说字、只发了表情包或语音的（施工 I-315，12-07 项目主人报引用以后发语音，引用和 @ 都没了）：指定的交给她发的头一样（工具结果 `sent` 里的图、语音）、用掉，她后面说的字不再带、也不自动引用和 @。图和引用、@ 同一条消息；QQ 的语音只能单独发，语音发成了以后驱动紧跟着补一条只有引用段、@ 段的（一个 @ 都没有的不补，语音没发成的不补）；Telegram 的图、语音自己带引用，@ 写进说明。`show` 的图、文件不带。

**守着它的**：`tests/quote.rs`：她 `qq_quote` 这个群的一条，下一句引用它、@ 发它的人、不 @ 叫她的人，答 `quoted`；下一轮不带；别的群的编号不记、答 `not-found`；引用她自己的不 @，同一轮也 `mention` 了发它的人的只 @ 一次。`tests/outbound.rs`：本该自动 @ 的情形，她挑了引用的引用她挑的、@ 发它的人。

**聊天记录**（C-1 上，设计 04；2026-10-23 项目主人定：聊天记录是通讯平台自己的数据，和核心没关系）：`crates/miyu-im/src/records.rs`（库）、`records/import.rs`（导入，I-127，设计 04 第四节）、`core/route/recording.rs`（记）。im 状态目录里的 `records.db`：人说的照记进场所会话的同一处记一份（群、补拉、私聊），她发出去的照回了编号的记，撤回标在那一条上、另记一件事，她被禁言、解禁记一件事，群里别人被禁言、解禁、被踢、退群、进群也记一件事（C-1 上补：驱动把群通知认成 `Event::Happened`，`onebot/happenings.rs`）；带的东西只记种类、平台编号、名字、大小。一个专门的线程排着写，不影响回不回；库打不开的记一行运行日志、照跑。每判一条照平台编号另记一笔判断（`judgments` 表，C-1 中上：消息记录页照它写回没回、为什么，她查聊天记录的工具不读）。页面服务直接开库读、搜、删（`site/records_page.rs` 的 `records.page`、`records.search`、`records.delete`，`records/read.rs`、`records/delete.rs`）。

**每人的用量**（I-134，设计 08 第二节第 2 条）：`crates/miyu-im/src/spent.rs`（库）、`core/route/charged.rs`（记）。核心的用量账本没有「人」这一项，im 照订阅的会话推来的 `model.called` 自己记：群的主线、支线照投影这条线在跑的那一轮回的人（`Projection::payers`，`projection/track.rs`），私聊照这一轮的 `turn.started` 的触发里有没有人说的话（主人在私聊里说的核心记成 `Person`，别人的是 `External`），有的记到对面那个人头上；看一眼这类桥开的轮次、压缩的摘要请求、辅助请求不记到人头上。四项用量加起来，一轮回了几个人的平分，余数给排在前面的。im 状态目录里的 `usage.db`：一行一笔（会话、序号、人、场所、时刻、份额），照（会话、序号、人）去重，桥起来照日志从头补不会重记；只留 31 天，记的时候每小时清一次。当场写（WAL）；库打不开的记一行运行日志、照跑。

**判额度**（I-135，设计 08 第二节第 1、3 条）：`crates/miyu-im/src/limits.rs`（三条线、每人的设置 `limits.toml`）、`core/route/quota.rs`（判）。进站链的 `Ctx.quota` 在组装的几处判好：群（`called.rs`）、陌生人和关了「忽略限流」的白名单成员的私聊（`strangers.rs`，照限流管不管），禁言解禁后补回的照会话的线再看一眼（`deferred.rs`）。会话：卡片 `rules` 里的 `limit_5h`、`limit_week`、`limit_month`（`lines::TOP`，`applied::limits`），用量照核心 `usage.query {group: ["venue"], from}` 一条线一次，桥自己的连接调；查到的留 `bridge.json` 的 `usage_refresh_seconds`（出厂 60 秒），过期了另起任务在后台查、这一条先照上一份判，一次都没查到、查失败的当没满（记 WARN）；没有卡片设了线的不查。人：im 配置目录里的 `limits.toml`（默认一组，单独设的整组替换），隔 5 秒看一眼改的时刻、变了重读；用量照 `usage.db`（I-134）。会话满了的：判官不问（`Passed.quota_full`，判断记 `unjudged: quota_full`），看一眼这一次不看、照间隔再排（`glance.rs`）。只记下的原因写 `quota_reached`，最近处理、消息记录页写 `quota`。

**使用限制页**（I-136，设计 08 第二节第 6 条）：侧栏「使用限制」（`#limits`，`im/site/pages/limits/`），紧挨着数据统计。三段：所有人的三条线、单独设置的人（一人一行三格，整组替换默认的，加一个照 `平台:号` 写）、最近 30 天用过的人（照 5 小时的用量排，最多 50 个，有线的写「用了 / 上限」，到了的标红）。页面服务 `site/limits_page.rs`：`limits.get` 读 `limits.toml`、只读地开 `usage.db`（`spent::top`）和聊天记录（`records::read::names`，名字照他最近一次说话时的），`limits.set` 整份替换 `limits.toml`（`People::from_page` 查：线是 1 到一万亿的整数或者空，人照平台上的人的写法、不重，有一处不对整份不收 `bad_params`；先写 `.partial` 再换名）。

**人格页**（I-145，设计 09）：侧栏「人格」（`#personas`，`im/site/pages/personas/`），紧挨着使用限制。给只装了核心和 im 的人改人格，照网页软件设置页的「人格」：卡片网格（名字、简单描述，默认的标「默认」；写错的写编号和 `check` 给的哪个文件第几行），「＋ 新建」先只填名字、建好接着开详情；详情浮窗里名称、简单描述、具体提示词、示范对话（一对一对）、人设提醒短语、子代理可选，点「保存」一起发一条 `persona.set`（提示词带 `persona.read` 的版本，`persona_conflict` 给「重新加载」），改了没存的点底、Esc、关闭不关；删除、恢复出厂先弹窗问（`shell/dialog.js` 的 `confirmFirst`）。最上面三行外观（I-146，`appearance.js`）：头像（不是正方形的先裁，`crop.js`）、主色（自动、核心给的候选色、自选）、背景图（悬停出更换、焦点，`focus.js`；透明度、模糊滑杆松手存，模糊到 0 删掉），换了当场存（只带这一样的 `persona.set`）；图先在浏览器里缩小（头像长边 512、1 MiB，背景图 2560、5 MiB），再 `blob.open`、`blob.write`、`blob.close` 分块传（`images.js`），取图照「人格@版本」缓存成 blob 地址，所以页面的内容安全策略给图片加了 `blob:`。都经页面服务的转发口 `core.call {method, params?}`（`site/core_call.rs`）：用这份登录的人自己的连接原样调核心，只放行一张白名单（人格、预设、模型、配置、密钥、上传这几类，别的拒 `not_allowed`），核心接了的交回 `{"result"}`、拒了的交回 `{"refused": {"reason", "message", "data"}}`（不当 im 自己的拒绝；`data` 是核心拒绝里的整份，I-148 换钉到核心 CA-2 以后才有）；页面用 `shell/core.js` 的 `core()` 拆开。

**预设页**（I-147，设计 09）：侧栏「预设」（`#presets`，`im/site/pages/presets/`），紧挨着人格，照网页软件设置页的「预设」：卡片网格（图标、名字、简单描述，默认的标「默认」，没设的照 `full`；`preset: null` 那一项不出），「＋ 新建」先填名字；详情浮窗都是当场存（`preset.set` 只带改的那一项）：名字、简单描述、图标（先列网页软件 `preset_icons` 的出厂那组，能搜整套 Lucide，「不用图标」发 unset）、无人值守步数（回应里有才画，只认正整数）、功能树（`tree.js`，照 `sections` 两列，只有软件包那组有总开关，带搜索）；删除、恢复出厂先问。列表部件和人格页共用 `personas/list.js`。

**模型页**（I-149 起，设计 09）：侧栏「模型」（`#models`，`im/site/pages/models/`），紧挨着预设，照网页软件设置页的「模型」。读 `model.list`、`config.schema`、`config.get {all}`（`state.js`），存一律一条 `config.set`（系统那一层，每项带 `expect`；`config_conflict` 先重读、写现在的值）。供应商那一栏（`providers.js`）：左边一家一格（核心给的图标照 data 地址画，所以内容安全策略的图片另收 `data:`），右边测试连接、编辑（`provider-form.js`，粘贴的密钥先 `secret.set` 存成新名字）、删除（系统配置写过才有，先问）、密钥、模型列表带搜索；点一个模型开设置浮窗（`detail.js`）。「＋ 添加供应商」（I-151，`add-provider.js`、纯逻辑 `add-logic.js`）：浮窗里照核心目录选一家（已配好、常用、本机的服务，搜索整份目录、自定义、手动填写），测试连接成了才「保存」，测不成给「重新设置」「跳过」，只写这一家。头上三个标签（I-152）：供应商；默认模型（`defaults.js`：对话、看图用 `shell/picker.js` 的按组选择器，看图只列看得了图的；语义检索下拉，没装的点不了）；模型池（`pools.js`：固定池排前没有删除，调用方式、勾选加成员、上移下移移除、子代理能选、新建删除）。会话浮窗选人格、预设、模型的格旁边一个「去编辑」（`venues/form.js`），跳到对应页。

**改群名片**（I-36，2026-10-23 项目主人定：她自己的、别人的都能改，「让它自己判断就行，这个没什么危害不用做限制」）：一件工具 `qq_set_card {user?, card}`（驱动的 `tools/card.rs`），只给群，`access` 是 `venue`。没写 `user` 的改她自己的，写了的改那个人的；`card` 去掉首尾空白，空的是清掉，最多 60 个字，写错的答 `bad-args`。调 `set_group_card`，成不成由 QQ 说（她不是管理员、改的是群主和管理员的被拒，照原话答 `failed`）；成了的答 `renamed-me {card}`、`renamed {who, card}`。不放进群管理插件的开关里。QQ 昵称、群名、专属头衔不做。

**查询信息**（I-44 做成群聊记录、群资料两个插件；I-91 并成一个，项目主人 10-30 定照后果分，和预设里的功能「查询信息」同一批）：驱动带的 im 插件，同群管理（`crate::lookups`）。`im-qq-lookup` 管只读的八件（`crate::tools::LOOKUPS`）：`qq_chat_history`、`qq_fetch_media`、`qq_avatar`、`qq_members`、`qq_notices`、`qq_group_files`、`qq_contacts`、`qq_activity_ranking`。登记时这几件带 `plugin`（核心 O-60），一个场所里插件关着的，那个场所的工具表里没有它们；总开关 `im.qq.lookup_on`（藏起来，在插件页里开关，进驱动配置项的名单 `settings::NAMES`），关了的不登记、改的时候重新登记。出厂开着，没有自己的页面和方法。「说话」那几件（不回复、发消息、引用、艾特、戳、贴表情、撤回、改群名片，预设里的「聊天动作」）不归插件，场所里一直有。 查聊天记录一次列最新的 30 条，更早还有的末尾一行 `history-more {msg}` 叫她拿最旧那条的编号写 `to=`：`to` 写消息编号的是「到这一条为止、不含它」（照库里的先后比，同一分钟的也翻得过去；施工 I-299，12-05 她照时间段往前翻一段话题查了 17 次）。工具面预算只剩几个字节，不另加参数。发言排行 `days` 认 1 到 30，答的先说哪几天（按日历天、今天写到现在为止，有记录以前的日子不算）、全群合计几条几个人、每天几条，再列前几名（施工 I-301，12-06 群里问「最近 15 天每天多少条」她答不上，被追问又把两天前查的对的数认成记错了）。旧的两个插件的开关（卡片上的、总开关）由仓库外的搬家脚本合成这一个：两个都开着才开。

**群黑名单**（I-357，2026-12-23 项目主人定：踢人时拉黑的要能解开）：一件工具 `qq_unblock {users?, query?, page?}`（驱动的 `tools/unblock.rs`），只给群，`access` 是 `venue`，归群管理（插件在这个群开着、她是管理员才做，跟着踢人的开关登记）。黑名单是 QQ 自己存的那一份，别的管理员踢黑的也在里面。没写 `users` 的列出来（一页 50 个，答 `blocked {total, shown, list}`、`no-blocked`）；写了 `query` 的只列昵称或者号里含着它的，不分大小写（答 `blocked-match`、`no-blocked-match`）；还有的末尾一行 `more {page}` 说下一页是第几页，拿 `page` 翻（I-360）。`users`、`query` 都写了的答 `bad-args`，不放人；空的 `query` 当没写。写了的（最多 32 个）先取一遍名单，不在上面的答 `not-blocked`、不交给 QQ，在的一次移出去，答 `unblocked`，QQ 说没移成的答 `failed`，几个人的照禁言、踢人的拼法。移出去只是能重新申请加群。成了的记进管理记录（动作 `unblock`，带名单上的昵称、`reason`），不算进排行。用的是 SnowLuma 的 `get_group_blacklist {group_id, start}`（回 `{members: [{user_id, nickname}], next_start}`，翻到空的一页、`next_start` 不往前走为止，最多 20 页）和 `delete_group_blacklist {group_id, user_id: [号]}`（回 `{failed: [号]}`）；OneBot 标准里没有，没有它们的实现（NapCat）回失败，照原话答。

**查管理记录的查找、翻页**（I-360，2026-12-27 项目主人要能照名字找、能翻到后面）：`qq_moderation_log` 的 `user` 写号也写名字（同 `qq_chat_history`）：正整数是号，整个对上才算；别的字照记录里的名字找，含着就算，不分大小写，有一条对得上，这个人的记录就全要（改过名、没记名字的不漏）；空的当没写。一页 `limit` 条，`page` 从 1 数，记录、排行都能翻，还有的末尾一行 `more`；没有那一页的答 `bad-args` 说有几页；第二页起头一行的 `shown` 写第几条到第几条（`51-62`）。查找、翻页和黑名单、群成员、通讯录共用驱动的 `tools/finding.rs`。

**读群公告**（I-37，2026-10-23 项目主人定）：一件工具 `qq_notices`（驱动的 `tools/notices.rs`），没有参数，只给群，`access` 是 `read`。调 NapCat 的 `_get_group_notice {group_id}`，新的在前、最多 10 条，一条 `[日期（UTC） 名字] 正文`（正文整条给（I-254，原来最多 500 个字）、换行写成空格、洗掉控制字符；名字照这个群缓存着的，没有的写号；读不出正文的不列），`; ` 隔开，答 `notices {count, list}`；没有的答 `no-notices`；NapCat 拒了的照原话答 `failed`。只读，不发公告。

**冒充提醒**（O-53，2026-10-17 项目主人定：识人术，免得她在群里被别人的名字带着走；照旧版的 `protected_identity_conflict`）：群里一条消息记下以后、判以前（「群消息」第 6 条），发的人的名字借了别人的，经核心的 `session.note` 在这一条后面记一块 `impostor` 事实（`core/route/impostor.rs`）。不占编号的几段同「提供者和不说话」。

1. **护着的名字**：终端管理员在这个群用过的名字（投影里带 `owner` 的人说的话的 `venue.name`），和她自己在这个群的群名片（同场所消息的 `my_name`，I-38 起两处共用一份：群成员缓存，没有的问一次 `get_group_member_info`，问不到的这个群 `member_names_seconds` 以内不再问；O-53 原来是问不到的永远不再问）。
2. **算借了**：发的人这一条的名字和护着的名字都转小写、去掉空白，含着就算（「老板本人」「米尤 bot」也算）；护着的名字不到两个字的不比。终端管理员自己（问 `venue.binding` 认的，小号也是；问不到的照他在这个群说过的话带不带 `owner` 兜底）不算；白名单成员照算。
3. **记什么**：模板 `im/data/facts/impostor.txt`（字段 `msg`：那一条的平台编号，`name`：借的是谁的名字），给模型看的字，登记在 `docs/ledger.md`。同一个群会话、同一个人借同一个名字，桥这次起来只记一块；换了名字、换了人再记。成了记一行 `INFO impostor noted session=… message=…`。
4. 只看群消息；私聊不看（私聊的对方本来就认得出是谁）。

**守着它的**：`tests/impostor.rs`（真核心拉起真桥、假 NapCat）：终端管理员叫「老板」说过话以后，小林叫「老板本人」记一块（第 2 条、「老板」），再说一句不再记；老王叫「米尤 」（她的群名片）记一块；终端管理员的小号叫「老板」不记；阿杰的朋友叫「阿杰的朋友」不记（只护终端管理员和她的名字）；判断照旧只记下。`src/core/route/impostor/tests.rs`：比法（小写、空白、含着、一个字的不比、取头一个）。

**发图**（O-51，2026-10-17 项目主人定：表情包包发的表情包在 QQ 里照表情发；设计 34 第二节第 5 条：QQ 里照 OneBot 图片段带 `sub_type=1`、`subType=1`，先后照她调的先后）：场所会话里一次工具结果带 `sent` 的（核心 X-19：扩展的工具回答里她发出去的图，记进 `tool.result.sent`，不发给模型），一张一条发进 QQ（`core/route/stickers.rs`）。不占编号的几段同「提供者和不说话」。

1. **读**：每张读 `blob`、`name`（没写的照 `alt`，再没有的写 `sticker`、`image`）、`sticker`；`blob` 不是字的那一张不要。经核心的 `blob.get {blob, session}` 一块块读（同「展示」第 3 条，`session` 是工具结果出现在的那条线），写成 `base64://…`；读不出的不入队，当没发出去办（第 3 条，`why` 是 `unreadable`、`detail` 是核心的原因码）。
2. **发**：走出站队列（「出站队列」），入队记 `ext.im.venues.queued {kind: "image", blob, sticker, line, turn}`，和她的字照事件的先后排：先说字再甩图、先甩图再说字都照她调的先后；被禁言着、没连着的排着，过期作废。交 NapCat 的是一个图片段的 `send_group_msg`、`send_private_msg`，`sticker` 的多带 `sub_type: 1`、`subType: 1`（两种拼写都给，照旧版）。群里发出去了记 `venue.delivered {line, turn, to: [], msg, text: "", images: [blob]}`。
3. **没发出去**（读不出、NapCat 回失败、过期、等不到、没连着）：`failed` 照记，另经核心的 `session.note` 给那条线记一块 `unshown` 事实（模板同「展示」第 4 条，`name` 照第 1 条），她下一步知道没到。
4. 补来的（订阅时从头补的）、这一轮不说话了的（`skip_reply`）不发（同「展示」）；支线里发的照主线发进群里。
5. 终端管理员的私聊归他本人：核心 W-6 再补（4a691ddc，O-51 补钉上）起 `blob.get` 认 `sent` 里的 blob，读得到；群会话、白名单成员的私聊同在主人名下（I-71），本来就读得到。
6. **语音**（I-250，2026-11-17 项目主人验收第 26 条：QQ 里她永远在发文件；核心 SD-1，say 交付方案「im」一节）：`sent` 里写了 `"voice": true`、`media_type` 是 `audio/` 开头的那一段是她说的话合成的语音（核心至多一段、10 MiB），不是音频的不认。照第 1 到 3 条读、入队（`kind` 照旧 `image`）、没发出去的记 `unshown`，发的时候照平台的语音消息发：QQ 是一个语音段 `{"type": "record", "data": {"file": "base64://…"}}`（NapCat 用 FFmpeg 把 mp3、wav 转成 QQ 认的格式，真机待试），Telegram 照格式挑 `sendVoice`（OGG、MP3、M4A）或 `sendAudio`（别的，如 WAV），都至多 50 MB。群里发出去了不记 `venue.delivered`（它只有字和图，同「展示」的文件）；聊天记录里她那一条记成带一段 `voice`。没名字的叫 `voice`。
7. **语音的上限**（I-250，核心 SD-1）：找会话（`venue.session`，「怎么走」第 7 条、「群消息」第 3 条）带上这个平台一段语音至多多少毫秒 `voice_max_ms`：QQ 是 60000（QQ 客户端自己录的最长 60 秒；经 NapCat 发更长的会怎样查不到，真机试出来不同再改，`onebot::VOICE_MAX_MS`），Telegram 没有时长上限不带。核心记进 `session.created`、派给扩展的 `tool.call` 原样带，`say` 合成长了的不交、回出错让她重说（2026-11-17 项目主人定：不退文件、不自动切）。找回的会话照造的时候的。

**守着它的（语音）**：`tests/voice.rs`（测试包带 `voice:` 登记一件工具 `speak`、答 `sent` 里一段 `voice: true` 的 `audio/mpeg`）：群里终端管理员 @ 她，她先调 `speak` 再说一句：先发一个语音段、内容是那段音频，再发字；`venue.delivered` 只有字那一条；群会话的 `session.created` 记着 `voice_max_ms` 60000，核心派给测试包的 `tool.call` 带着它。`stickers/tests.rs`：`voice: true` 的照语音认、格式照写的，不是音频的不认。Telegram `media/tests.rs`：MP3、OGG 照 `sendVoice`，WAV 照 `sendAudio`。

**守着它的**：`tests/stickers.rs`（真核心拉起真桥、假 NapCat，测试包 `miyu-im-test-hook` 带 `sticker:` 登记一件工具 `sticker`、答 `sent` 里一张表情包）：群里终端管理员 @ 她，她先调 `sticker` 再说一句：先发一个带 `sub_type`、`subType` 是 1 的图片段、内容是那张图，再发字；`venue.delivered` 的头一条 `images` 是那张图、正文空的；入队的照先后是 `image`、`reply`。白名单成员的私聊、终端管理员的私聊（O-51 补，钉回 f4eb1b1e 时是红的）一样。禁言着、`queue_expire_seconds` 是 1：图过期作废，记一块 `unshown`（`why="expired"`、名字照 `alt`）。`src/core/route/stickers/tests.rs`：只认工具结果的 `sent`，名字的取法，`blob` 不是字的不要。

**禁言**（O-50，2026-10-17 项目主人定：禁言那一刻、解禁那一刻各注入一次上下文；禁言以后不久判了要回的排着，解禁以后回，超出的丢掉，「就当是被禁言之后比较近的消息还看得到，再往后的就不看了，因为被禁言的人会暂时离开群聊」；施工时定：窗口 5 分钟、最多 3 条，放 `bridge.json`）：她被禁言时出站排着、过期作废照旧（「出站队列」第 5、7 条），另外三件（`core/route/muted.rs`、`deferred.rs`）。不占编号的几段同「提供者和不说话」。

1. **事实**：记了 `ext.im.venues.muted`（O-50 起 `body` 多 `by`：`operator_id`，没带的、0 不写）以后，经核心的 `session.note` 给这个群会话记一块 `muted` 事实（模板 `im/data/facts/muted.txt`，字段 `by`、`duration`：`by` 照群成员缓存里的名字，没有的写号，不知道的空着；`duration` 照「平台工具（一）」第 5 条的写法，`10m`、`1h 30m`）。解禁时记 `ext.im.venues.unmuted {why, by?}`（`why` 是 `lifted`：NapCat 推来 `lift_ban`、禁 0 秒；`expired`：到点），再记一块 `unmuted` 事实（`unmuted.txt`，字段 `why`、`by`，到点的 `by` 空着）。解禁的通知来时投影里本来没禁着的（到点已经补记过、通知重了）什么都不记，运行日志一行 `INFO unmute ignored, not muted`。
2. **到点**：QQ 到点不推通知。投影另记还没记解禁的禁言到什么时候（过了点也留着），跟核心的那一头照它醒（和出站排着的醒的时刻取早的，`sending.rs` 的 `wake`）；醒了先把到了点的一个个补记解禁（第 1 条），再看排着的。桥起来时投影里有过了点没记解禁的，头一次醒就补记。
3. **排着**（「群里怎么叫她」第 5 条改）：进站链的 `Ctx.muted` 改成「被禁言着，而且从这一回禁言记下的时刻到此刻不少于 `bridge.json` 的 `mute_window_seconds`（出厂 300）」：窗口以内照常判（过判官的照问），窗口以外的照旧只记下（`record_only`、`muted`）。判下来要回、这时还禁着的不开轮、不贴表情，排在桥的内存里（按群会话），判断记 `outcome: deferred`（投影不把它算进判过要回、还没回完的）；运行日志一行 `INFO reply deferred while muted venue=… message=…`。桥重启就丢（少见，丢了只是解禁以后少回几句）。
4. **解禁以后回**：记了解禁的事实以后照先后办排着的：同一个人的几条并成一条（排在他头一条的位置，序号照先后接，判断、命令编号取他最后一条的）；最多回 `bridge.json` 的 `mute_replies`（出厂 3）条，多的丢掉；别人的先看限流（套到这个群上的 `rate`、这一刻投影里别人开的回合，前一条开的轮算进去），满了的丢掉（终端管理员、白名单成员本来不受限流，照回）。回的照分派开一轮、并进一轮（`lanes`，同「群里怎么叫她」第 6 条），成了的贴表情。丢掉的不出声，只记一行运行日志 `INFO deferred reply dropped venue=… message=… why=too_many|rate_limited`。

**守着它的**：`tests/muted.rs`（真核心拉起真桥、假 NapCat）：群主禁她 5400 秒记一块 `muted`（`by` 是群主的名字、`duration` 是 `1h 30m`），解禁记一块 `unmuted`（`lifted`、群主），重了的解禁通知不再记；禁言时终端管理员两条、小林一条都排着（`deferred`），`mute_replies` 是 1：解禁以后终端管理员的两条并成一轮（`triggers` 是那两条），小林的丢掉（`too_many`），群里什么都没多发；`mute_window_seconds` 是 1：过了 1 秒终端管理员 @ 她只记下；一小时一轮的群：小林、老王、终端管理员都排着，解禁以后小林那一轮开了，老王的丢掉（`rate_limited`），终端管理员照回。`tests/queue.rs`：禁言时终端管理员 @ 她排着、主线那一轮的话排着，解禁的通知来了先发排着的话、再回排着的那一条，`unmuted` 是 `{why: lifted, by: 40004}`；禁言改短成 1 秒，到点补记 `unmuted {why: expired}`、照样回排着的那一条。`tests/frames.rs`：`operator_id` 读成谁禁的，写成字的也认，没带的、0 是不知道。

**场所卡片**（O-58 上，2026-10-17 项目主人定：后台页按场所给卡片，版式是左边列表、右边详情；群相关四项挪进卡片，睡觉时间、触发词、看得到 QQ 号留在配置项里当默认；私聊卡就是白名单成员；前端凑活、重在后端）：白名单里的群一张、白名单成员一人一张，「其他群」一张兜底（出厂关着），「其他私聊」一张管陌生人（出厂不回复，O-60）。不占编号的几段同「提供者和不说话」。

卡片带平台（I-80，设计 07 第 7.3 节）：
- 群卡、私聊卡多一格 `platform`，没写的是 `qq`（I-80 以前存的都是 OneBot 的），写盘时 `qq` 不写：只用 QQ 的人 `cards.json` 不变。
- 「其他群」「其他私聊」一个平台一套：QQ 的照旧在 `other_groups`、`other_privates`，别的平台的在 `others.<平台>.groups`、`privates`，空的不写。挂着的平台没写过的照空卡（出厂不回复）。会话默认值不分平台。
- 拼出的规则都带 `platform` 条件（会话默认值除外）；别的平台的文件名前面加 `<平台>~`（`70-card-tg~g--100.toml`）。
- 白名单、认出来的终端管理员照平台上的身份存（`qq:20017`），「其他私聊」只排开同一个平台的。
- 插件开关照（平台，群/私聊，号）查，「其他群」「其他私聊」的开关一个平台一套。
- 卡片的几个方法（`cards.save_one`、`cards.add`、`cards.remove`、`cards.overview`）认 `platform`：卡上写了的照卡，没写的照参数的 `platform`，都没写的只挂一个平台时是它，挂了几个的拒 `bad_params`。卡交给页面时带 `platform`。
- 两页（群、私聊）只画后台页那个平台（第一个驱动的）的卡。im 网页的会话页照选中的连接问 `cards.get {platform}`（I-85 中，第 4 条）。

1. **存在哪**：im 的状态目录里的 `cards.json`（`rules/cards/store.rs`），和状态文件同一个目录，由桥读写：先写临时文件再改名，和盘上一样的不写。不放核心的配置（核心配置没有「每个群一组设置」这种结构），不写进配置目录的 `venues.d/`（管理员手写的，页面写进去会冲掉注释）。没有的是没有卡片；读不成、超过 1 MiB、不是这个样子的照没有卡片用，运行日志一行 `WARN venue cards unreadable`，不挡桥起来。
2. **几格**（`rules/cards.rs`，每一格可选，没写的照下面几层）：`{"other_groups": {格}, "other_privates": {格}, "groups": [{"id": 群号, "set": {格}}], "privates": [{"id": 号, "set": {格}}]}`，认不得的格不收。
   - 群卡、「其他群」卡：`on`（拼成 `allow`：群卡没写的接，「其他群」没写的不接）、`persona`、`extra_prompt`、`keywords`、`managers`、`sleep`、`rate`、`show_ids`（同名的规则属性）、`glance`（时不时看一眼，I-89：只有群卡、会话默认值拼，「其他群」不拼）、`long_text`（`split | image | forward`，`forward` O-59 下）、`long_chars`（0 是不算长文）、`final_only`（仅发送最终消息，O-57；这几格并进同一张 `outbound` 表）。
   - 私聊卡：`persona`、`extra_prompt`、`long_text`、`long_chars`、`final_only`。去句号是通用的配置项 `im.strip_period`（O-58 补二，2026-10-19 项目主人定），不进卡片。睡觉、限流本来就不管白名单成员，不给。
   - 「其他私聊」卡（O-60）：`on`（「回复」，拼成 `allow`，没写的不回复）、`persona`、`extra_prompt`、`rate`、`long_text`、`long_chars`、`final_only`。睡觉时间照配置项那一层的私聊默认，不在卡上。
3. **怎么拼成规则**：一张卡一份规则文件、一条规则，来处同配置项那一层是 `Source::Settings`，文件名 `70-card-a.toml`（「其他群」）、`70-card-b.toml`（「其他私聊」，O-60）、`70-card-g-<群号>.toml`、`70-card-p-<号>.toml`：排在 `60-settings.toml` 后面，系统里名字排在后面的照旧盖它。「其他群」那一条匹配 `{kind = "group", not_group = [名单里的群号]}`（群聊内核 O-58 上加的条件，`chat.md` 第一条）：名单里的群不继承它设的格。「其他私聊」那一条匹配 `{kind = "private", not_user = [白名单成员的号, 认出来的终端管理员的号]}`：只管陌生人（「陌生人的私聊」第 2 条）。同一个号写了两张的只拼第一张。问题、来处照文件名说成哪一张卡：运行日志多一格 `card={"kind":…,"id":…}`，`venue show` 印「群 777 的卡片」「卡片「其他群」」「卡片「其他私聊」」「私聊 20004 的卡片」（`venue/card-*`）。
4. **`cards.get {platform?}`**（后台页调，读的一头照推送交到跟核心的那一头，`core/route/cards.rs`）：回 `{platform, cards, defaults, whitelist, groups, friends, personas}`。写了 `platform` 的（I-85 中，im 网页的会话页照选中的连接问）只交那个平台的一份：`cards` 里只有那个平台的群卡、私聊卡，`other_groups`、`other_privates` 两格放那个平台的，没有 `others`；默认值表的键只写号；白名单、她在的群、好友照那个平台。没写的照旧交整份（`cards.save` 整份读、整份存，别的平台的卡不丢），默认值表里别的平台的键写成身份 `<平台>:<号>`，白名单、群、好友照第一个驱动。
   - `defaults`：卡片下面几层（出厂、配置项、系统的规则，`Venues::beneath`）套到这个场所上的样子，照卡片的格写 `{value, from}`，`from` 是 `factory`、`setting`、`system` 或 `null`（没有规则设到）；`on` 没设的是接话。`other_groups` 照群号 0 套，`other_privates` 照号 0 的私聊套（O-60，`on` 没设的是不回复），`groups`、`privates` 照号作键。
   - `whitelist`：`im.whitelist` 里这个平台的号。`groups`、`friends`：连着的号都问 NapCat 的 `get_group_list`（`{id, name, members}`）、`get_friend_list`（`{id, name}`），同一个号只留第一行，问不到的是空的。`personas`：核心的 `persona.list`，写错的人格不列。
5. **`cards.save {cards}`**：读不成卡片的样子拒 `bad_params`；拼成规则交群聊内核读，有问题的不存，答 `{saved: false, problems: [{card, key, code, got}]}`（不拒：核心转方法的错误只带原因，带不过 `data`）；写不进盘的拒 `not_saved`；存好了答 `{saved: true}`、当场换上（`Venues::set_cards`），私聊找过的会话都忘掉、下一条照新的卡片再找（O-60：卡片关了的陌生人不再接，同白名单换了），运行日志 `INFO venue cards saved groups=… privates=…`，下一条消息就照新的套。
6. **附加提示词**（`core/route/titled.rs`）：场所规则的 `extra_prompt` 照出厂模板 `im/data/system/note.txt`（登记在 `docs/ledger.md`）的外壳 `<venue_note>…</venue_note>` 裹好，和群名那一段（「群名」）一行接一行拼成一段，经 `system.append` 放进这个场所会话的 system 尾部：核心照扩展、照会话只留一层，后交的整段替换前面的。原文原样放、不转义（管理员写的几行字，和群名那种别人改得了的字分开）。每一条消息进来都照这一刻的规则放：群里判以前放好；私聊交以前先找到会话放好（会话找过的、照规则接的白名单成员和陌生人先找，交的时候本来也要找、不多问一次；终端管理员照旧只问一次，O-60），这一条开的轮就带上。规则删了提示词、群名也没有的交 `null` 去掉那一层。成了记 `INFO venue tail set session=… cleared=…`。
7. **配置项**：清单去掉 `groups`、`other_groups`、`group_rate`、`other_group_rate` 四项（还没发布，不搬老值：配置文件里留着的核心报不认识的键警告）。O-58 补二多 `strip_period`（去掉末尾的句号，开关，出厂开）：配置项那一层的第 4 条规则，开着不写，关了写 `outbound = { strip_period = false }`、管全部群和私聊。
8. **还没有的**：卡片里的模型等核心的 `session.configure {model: null}`（第 5 件）；改人格对已经造好的场所会话生效等核心的 `session.configure {persona, preset}`（第 6 件，换前先压缩）；功能开关另一步。页面见下面「场所卡片的两页」。

**守着它的**：`tests/cards.rs`（真核心拉起真桥、假 NapCat，经网页的样子调方法）：存了卡片当场套（名单外的群只记下 `not_allowed`、名单里的回、卡片关了去句号的留着「。」、打开「其他群」名单外的也回）、写错的卡答 `saved: false` 和每一条问题（哪张卡、哪一格、原因码）、不是卡片样子的 `bad_params`、盘上不变；`cards.get` 交卡片、默认值和来处、她在的群、好友、白名单成员；附加提示词接在群名后面、私聊第一轮就带上、删了下一轮没有。`src/rules/cards/tests.rs`：每一格落到对的属性、删掉的插嘴和两项参数读成没写（I-88）、名单里的群不继承「其他群」、重复的号只拼第一张、文件名认得回、问题说得出哪张卡、认不得的格不收。`tests/reload.rs`：存了卡片不等隔够就换、排在配置项后面、系统里排在后面的盖它。测具（`support/group.rs`）起来前写一份打开「其他群」的 `cards.json`，测试的群照老的默认接话。

**仅发送最终消息**（O-57，2026-10-18 项目主人定：群聊出厂开、私聊出厂关，三种卡都能改）：开了的场所只发她这一轮最后那段，调工具时说的话不发。`core/route/speak.rs` 的 `say_or_hold`、`turn_closed`，扣着的记在 `core/route/quiet.rs`（和「不说话」放一起）。不占编号的几段同「提供者和不说话」。

1. **判**：这个场所此刻的参数 `outbound.final_only`（`chat.md` 第八条；出厂参数关，出厂场所规则 `50-defaults.toml` 给群打开）。
2. **扣着**：她的一条回复带工具调用块的，里面的字先扣着，照（她说话的那条线，回合编号）记：同一回合再扣的换掉它，空的不扣。
3. **最后那段**：同一回合后面不带工具调用的回复当场发，扣着的丢掉；它没有字的发扣着的（兜底）。
4. **回合结束**（`turn.ended`）还扣着的（最后一步带着工具调用、工具结束了这一轮，例如发表情包）：这时发出去。群的主线、支线、私聊各照自己那条线收到的 `turn.ended`。
5. **不说话**（`skip_reply`）的那一轮：扣着的丢掉。
6. **补发**（`revive`）：设了的场所里带工具调用的几步不补。

**守着它的**：`tests/final_only.rs`（真核心拉起真桥、假 NapCat，她照台词边说边调工具）：设了的群只发最后那段、入队只有它；先说一句再只发表情包结束这一轮的，回合结束时发那一句；调了不说话的一句不发；私聊出厂每一步都发。`src/core/route/quiet/tests.rs`：扣着的照（线，回合）放、取，同一回合换掉，不说话的丢掉，认得出工具调用块。出厂的群规则打开它（`miyu-chat` 的出厂规则测试），卡片默认值的来处是出厂。

**场所卡片的两页**（O-58 下，2026-10-17 项目主人定「整页加表单」，核心设计 33 第十节、`widgets.md`「整页里能改」，核心 X-15 再补；2026-10-18 定群、私聊分两页，命令 `/qq-groups`、`/qq-friends`）：`core/route/pages.rs`（谁在看、推、三个方法、改白名单）、`rules/cards/page.rs`（拼内容，纯逻辑）、`rules/cards/edit.rs`（部分更新、加、删，纯逻辑）。不占编号的几段同「提供者和不说话」。

1. **清单**：`capabilities` 加 `widgets`；两段 `[[widget]]`，`place = "page"`：`groups`（标题「QQ 群」，命令 `qq-groups`）、`friends`（「QQ 私聊」，`qq-friends`）。
2. **谁在看、推**：核心发 `widget.watch {widget}` 的记下、当场推一份，`widget.unwatch` 的拿掉。卡片变了（三个方法、`cards.save`）、白名单变了（推来的配置、三个方法改的）以后在看的都重推。推的时候卡片、默认值（`cards.get` 同一份算法；私聊页照白名单成员算）当场算好，她在的群、好友、人格另起任务问齐了（同 `cards.get`），拼好经 `widget.set {widget, content}` 推；核心拒了的记一行 `WARN page not pushed widget=… why=…`。
3. **内容**（一段跳到另一页的按钮在前：网页画在列表上面一行；再是 `sections`）：
   - 「群」页：「其他群」一项（编号 `other`）在最前，然后名单里的每个群（编号是群号，标题照群名、没有的写号，副标题群号）；`state` 照接不接话 `good`、`off`。`add`：「加一个群」，选项是她在、还没有卡的群（`群名（群号）`，值是群号）。
   - 「私聊」页：「其他私聊」一项（编号 `other`，O-60）在最前，`state` 照「回复」开关；然后白名单成员每人一项（编号是号，标题照好友昵称），没有卡的照空卡画；不在白名单里的卡不列。`add`：「加一个人」，选项是好友里还不在白名单的（值 `p:<号>`）。
   - 一项里小标题加表单，一组一张、各自保存（`submit.call` 是 `cards.save_one`，参数带这张卡 `{"card": {"kind", "id"?}}`）：群卡四组（对话：接话、人格、附加提示词；触发：触发词、管理的人、看得到 QQ 号；节奏：睡觉时间、限流；发出去：仅发送最终消息、长文、长文阈值），私聊卡两组（对话：人格、附加提示词；发出去：三格），「其他私聊」三组（对话：回复、人格、附加提示词；节奏：限流；发出去：三格）。「回复」一格原来叫「接话」（O-58 补二改）。删得掉的底下一个「删掉」按钮（「其他群」「其他私聊」没有）。
   - 每一格的 `value` 是卡片上写的，没写的 `null`；`default.text` 照默认值写成「默认 · …」，默认值有值、类型对得上控件的另写 `default.value`（核心 X-15 三补：开关布尔、数字是数、字、字的数组，下拉要是选项里的值；没有的、默认的人格删了的不写，O-58 下补），头照它画 `null` 的样子。管理的人页面上只写号，存的时候补上 `qq:`。人格的选项是核心列的，卡片上写着、列表里没有的照样放进去。插嘴、长文是下拉，阈值是 0 到 100000 的整数。
   - 字照 `im/data/cards/human/page.json`（每个键三种语言并列，不放进 `human/`：那里只放语言文件）；三种语言并列交给核心挑，编成 JSON 超过 60 KiB 的换成只有桥这时的语言，还超的从后面去掉几项（选项、项数照核心的上限：选项 100 个、项 200 个）。
4. **`cards.save_one {card, values}`**：只有改过的格，`null` 是恢复默认。每一格先单独照卡片的样子读：认不得的（`unknown_key`）、类型不对的（`value`）报在那一格上；都读得出的合进去，拼成规则交群聊内核读，有问题的报在对应的格上（`allow` 是 `on`，出站表里的去掉 `outbound.`）。删掉的「插嘴」`chatty`（I-88）照没写收下、存的时候不写。答 `{saved: false, problems: [{key, message}]}`（`message` 照桥的语言：读不出的「写法不对」、没有这一格的「没有这一格」，规则写不对的照那一格该怎么写说，限流是「要写成 3/60s 这样：60 秒最多 3 条」，没有现成说法的只说写法不对，不给人看原因码）；那张卡不在的 `{saved: false, message}`；白名单成员还没有卡的先建一张；存好了 `{saved: true}`、写盘、换上、重推。
5. **`cards.add {value}`**：群号是群卡；`p:<号>` 是私聊：先经核心的 `config.set {layer: "system", changes: [{key: "im.whitelist", value, expect}]}` 把 `qq:<号>` 加进白名单（核心 T-9 补）。`expect` 先照桥看到的白名单写；核心答 `config_conflict` 带回系统那一层写着的，和桥看到的是一回事的（没写而名单是空的、写的就是这一份）照它再试一次，对不上的答「白名单刚被别处改过」。再加一张空卡，答 `{id}`；已经有的照答。
6. **`cards.remove {card}`**：删掉那一张；私聊的照上一条把那个号移出白名单；「其他群」「其他私聊」拒 `bad_params`。
7. 三个方法照旧经 `package.methods` 登记（「后台页」第 2 条），不进 `[export]`；读的一头照推送交给跟核心的那一头。
8. **还没有的**：卡片的模型（核心第 5 件）；改人格对已有会话生效（核心第 6 件，人格一格的说明写着「新开的会话才换」）。

**守着它的**：`tests/pages.rs`（真核心拉起真桥、假 NapCat，头订阅整页、经 `package.call` 调）：「群」页打开就推（「其他群」在前、群名、可加的群、跳到私聊页）；存一张表单只改交来的格、管理的人补上 `qq:`、推新的；类型不对的报在那一格、盘上不动；加群、删群；「其他群」删不掉。「私聊」页：加一个人写进系统配置的白名单、推出他那一项；存一张表单建上他的卡；删掉移出白名单。`src/rules/cards/page/tests.rs`、`edit/tests.rs`：两页的结构和每一格、默认值的说法、删了的人格、太大了换一种语言再去掉几项、字三种语言都齐；部分更新、`null`、读不出的格、规则的问题换回卡片的格、加和删。

**陌生人的私聊**（O-60，2026-10-19 项目主人定：陌生人私聊接不接、怎么回由一张「其他私聊」卡管，出厂不回复；卡上回复、人格、附加提示词、限流、仅发送最终消息、长文、阈值，去句号是通用的配置项）：`core/route/private.rs` 认陌生人、`core/route/strangers.rs` 过进站链、记开过的回合。不占编号的几段同「提供者和不说话」。

1. **认陌生人**：私聊来的人不在白名单里、这个私聊套出来的规则 `allow` 是开着的（「其他私聊」卡打开了），才经核心的 `venue.binding` 问他是不是终端管理员（`terminal_admin`，问到的照 `binding_seconds` 记一阵）。卡关着的不多问这一趟，照原来办（第一条第 7 条）。是终端管理员的照原来办，并把他的号加进卡片排除的名单；不是的是陌生人；问不到的照原来办（核心那头不接）。
2. **卡片只管陌生人**：「其他私聊」卡拼成的那一条排除白名单成员的号、认出来的终端管理员的号（「场所卡片」第 3 条）。白名单变了、新认出一个终端管理员，规则当场整份重读（同卡片存了）。卡片存了，私聊找过的会话都忘掉（「场所卡片」第 5 条）：聊过的陌生人在卡片关了以后的下一条照第一条第 7 条不接。认出来的终端管理员记在桥的内存里，桥重启从白名单起、再问到的再加；他第一次私聊时还不在名单里，问出来以后才往下走，套不到他的会话上。
3. **过进站链**：陌生人的一条私聊照群里的进站链判（`miyu_chat::Chain::builtin`，发的人是普通成员，私聊一律冲她来）：`not_allowed` 的照原来不接；睡觉时间、限流满了的只记下、不开回合（场所的格带 `ambient`，睡觉的另带 `asleep`），不出声，运行日志 `INFO stranger recorded only venue=… why=…`；放行的照白名单成员的办法接会话（照规则带人格、预设、工作区）、开一轮回复。
4. **限流**：陌生人的私聊没有投影，放行开过的回合时刻记在桥的内存里（按场所，只留一天以内的），桥重启从空的开始。额度照卡片的「限流」，没写的照出厂规则私聊的那一档。
5. **附加提示词、人格、长文、仅发送最终消息**：照这个私聊套出来的规则，同白名单成员（「场所卡片」第 6 条、「长文」「仅发送最终消息」）。

**守着它的**：`tests/strangers.rs`（真核心拉起真桥、假 NapCat，头经 `cards.save` 打开卡片）：打开了的陌生人私聊她回；限流满了的、睡觉时间里的只记下、不开回合、不出声（睡觉的带 `asleep`）；卡片的附加提示词只进陌生人的会话，终端管理员认出来前后都不套；卡片再关上，聊过的陌生人下一条不进会话。`tests/whitelist.rs`、`tests/private.rs`：卡片关着（出厂）的陌生人照旧不接，不多问 `venue.binding`；卡片打开、核心答不了 `venue.binding` 的也不接。`src/core/route/strangers/tests.rs`：开过的回合照场所记、一天以前的扔掉。`src/rules/cards/tests.rs`：「其他私聊」卡每一格落到对的属性、排除名单。`tests/venue.rs`：`venue show` 说「卡片「其他私聊」」、白名单成员不套它。

**长文**（O-59 上，2026-10-18 项目主人定：场所卡片里「长文」拆成几条、转成图、合并转发，出厂转成图；阈值每张卡能改，出厂 300 个字；转成图调渲染包，核心仓库设计 36 第八节）：`core/route/long.rs`。不占编号的几段同「提供者和不说话」。

1. **判**：她的一句话过了出站链（「群里怎么叫她」第 9 条、「怎么走」第 10 条）以后，照这个场所的参数（`chat.md` 第八条 `outbound.long_text`、`outbound.long_chars`）：`image`、阈值不是 0、清理过的全文超过阈值个字的算长文；别的照旧拆段。补发（`revive`）的照剩下没发的那几段判。
2. **画**：经核心的总线 `bus.call {"name": "render", "method": "markdown", "params": {"markdown": 全文}}`（施工 I-213，核心设计 67：谁提供 `render` 就叫谁画，官方的是 `render`；清单早有 `packages.call`），回来的每一页经 `blob.get`（不写 `session`：渲染包传的在管理员名下）读成 `base64://…`。画加读等至多 15 秒，桥这一头等着（长图要和她前后的话守先后，同发表情包读图）。哪一步不成（没装、没开、拒了、超时、读不出）整句照拆段发，运行日志 `WARN long text not drawn venue=… chars=… why=…`；成了 `INFO long text drawn venue=… chars=… pages=…`。
3. **入队**（「出站队列」）：一页一段照先后。第一页正文是全文：入队记 `reply`（另带 `blob`），算进这一回合发出去的（群里进投影、私聊进 `Spoken`），带引用和 @（拼在图片段前面，同一条消息）；后面几页入队记 `image`。群里发成了的记 `venue.delivered`：第一页 `text` 是全文、`to` 是回的人，后面几页 `text`、`to` 空；`images` 都是那一页的 blob。没发出去的：第一页照她的话退信，后面几页照发图记 `unshown`（名字 `long-text-<第几页>.png`）。
4. **配色**照渲染包自己的配置（出厂纸色）。
5. **入队的一段多一格「正文是什么」**（O-59 下，`sending.rs` 的 `Body`）：字（原来的）、图（`base64://…`，回执的长图）、合并转发（几段字、节点上的名字）。交 NapCat 时照它拼动作；她发出去的图、长文画成的一页照旧在「是什么」里带着图。
6. **合并转发**（O-59 下）：照 `split_chars` 拆成几段，一段一个节点 `{"type": "node", "data": {"user_id": <机器人号>, "nickname": <她在这个群的群名片，没见过的、私聊写机器人号>, "content": [文字段]}}`，经 `send_group_forward_msg {group_id, messages}`、`send_private_forward_msg {user_id, messages}` 发成一条。她的话入队一段：正文是全文、算她的话（进投影、去重、退信、补发都认），入队记 `reply` 带 `forward: true`，发成了记 `venue.delivered`（`text` 是全文）。引用、@ 带不进合并转发：这种发法不带（她 `mention` 的照旧算用掉）。运行日志 `INFO long text forwarded venue=… chars=…`。
7. **命令回执**（O-59 下，`receipt.rs`）：照这个场所的长文判（原文，回执不过出站链）：转成图的画成了一页一段入队（正文的种类是图，画不成的照原文一段），合并转发的一段；撤不撤照原来的，每一段各撤各的。回执的长图不记 `venue.delivered`、发不出去不记 `unshown`（回执不是她的话）。
8. **主动发消息**（O-59 下，`outreach.rs`，「主动发消息」）：照对方场所的长文判，在发的那个任务里办：转成图的调渲染包画、一页一条（画不成的照拆好的几段），合并转发的发一条；答的 `sent` 是发了几条。
9. **还没有的**：后台页改这两格见「场所卡片的两页」。

**守着它的**：`tests/long_text.rs`（真核心拉起真桥、假 NapCat，测试包扮渲染包答两页）：合并转发的长回话发成一条（节点是机器人号、过了出站链的全文）、入队带 `forward`、记 `venue.delivered`；群里的回执超过阈值的照合并转发、转成图的发成两页；别的包 `chat.send` 的照对方场所转成图（答两条）、合并转发（答一条）（O-59 下）；超过 300 个字的回话照先后发成两条图片段、内容是那张图，入队 `reply`、`image`，`venue.delivered` 第一页带全文、第二页空，渲染包收到的是全文、`from` 是 `onebot`；不长的照发字、不调渲染包；渲染包没装的照发字；群写了 `long_text = "split"` 的照发字。`src/core/route/long/tests.rs`：只有转成图、超过阈值的才算（等于的不算、0 不算），出厂转成图、300；画成的一页引用和 @ 在图片段前面。

**群名**（O-49，2026-10-17 项目主人定：她在群里要知道是哪个群，群名、群号都带上；施工时定：放在 system 尾部、隔一阵问一次）：群会话的 system 最后一段写着群名和群号（`core/route/titled.rs`）。不占编号的几段同「提供者和不说话」。

1. **什么时候问**：群里一条消息交给核心以前（I-54 起：问到的群名要带进这条消息的格的 `place`，原来是记进场所会话以后），这个群上一次问到此刻不到 `bridge.json` 的 `group_info_seconds`（出厂 3600）的不问（I-54 起按群记，原来按会话）；该问的经收进这条消息的那个机器人号现在的连接调 `get_group_list {no_cache: true}`，取这个群那一行的 `group_name`（I-361：要 QQ 上现在的，SnowLuma 不带 `no_cache` 的照它记着的群列表答，群改了名那一份不变；原来调 `get_group_info`，NapCat 的那个不认 `no_cache`，SnowLuma 的现取时还要另查群等级，等级查不到整个算没成）：去掉控制字符、截到 64 个字符（同发的人的名字），记下。空的、没连着、失败、等不到的记一行 `DEBUG group name unknown`，照上一次知道的；没问成、又从没知道过的再问一次 `no_cache: false`，照它记着的（I-361；知道的不这么问：它记着的可能更老），还是没有的这一次不放，下一次照样隔这么久再问（NapCat 一卡，不能每条消息都等一个时限）。补拉回来的（「补拉」）照同一份。
   **改名的通知**（I-361，2026-12-31 项目主人报：群改名以后 im 里记的、AI 查到的还是老名字）：NapCat、SnowLuma 推来的 `notify` 通知里 `sub_type` 是 `group_name` 的认成 `Event::GroupRenamed`（`onebot/renamed.rs`；`name_new` 不是字的不认，谁改的不看），记着的群名当场换成它（洗法同上，洗完空的不动），算这一刻问过（不另外问；列表慢一拍的也盖不回老的）；会话找到过的，第 3 条那一段（附加提示词先放好）、第 6 条的标题一起换，没人说话的群也跟着变；下一条消息的 `place` 是新名字。通知漏了的，隔够了再问时照样换。
   **列群**（I-361）：后台页的会话列表、场所卡片、群管理面板、`qq_contacts`、照名字找群都经驱动的 `Link::groups`，调 `get_group_list {no_cache: true}`，群名是现在的；QQ 端回失败、等不到的，再调一次 `no_cache: false`，照它记着的列。一次列全部的群，和同时问的好友列表一样每次都问，不另设缓存。
2. **写成什么**：照出厂的模板 `im/data/system/group.txt`（给模型看的字，登记在 `docs/ledger.md`；桥起来时和事实的模板一起读、查字段，只认 `name`、`id`）：`<venue>QQ group "{name}" ({id})</venue>`，字段照模板的规矩转义（群名是群里的人改得了的字）。
3. **怎么放**：消息记进场所会话以后、判以前，经核心的 `system.append {content, session}` 放进这个群会话的 system 尾部（核心的 `extensions.md`「放在 system 尾部的」；清单 `[process] capabilities` 加 `context.system`）。写的和上一次放的一样的不交；成了记一行 `INFO venue tail set session=…`（O-58 上和附加提示词拼成一段，原来是 `group title set`），核心拒了的记 `WARN venue tail not set session=… reason=…`、不再试（下一次该问时照样再交）。放在 system：一直在、压缩不掉；群名很少改，改了才换一次（system 一换，这个会话前面的缓存作废）。核心只在内存里记着、照快照钉着：核心重启以后照钉的，桥重启以后再交一样的不换。
4. **支线**（O-36）：分叉以后、开轮以前，照主线放过的那一段给支线也放一份：支线第一次请求的 system 和主线的一样（「守着它的」群里的支线那一条照旧逐字节比）。主线还没放过的不放。
5. **私聊**（I-246，2026-11-17 项目主人验收第 16 条：私聊里问她在哪说话，她答成群里；core1 同日定场所会话的「在哪、和谁」归 im，核心的 VN-1 只管本机会话）：照出厂模板 `im/data/system/private.txt`（登记在 `docs/ledger.md`）写 `<venue>{platform} private chat with "{name}" ({id})</venue>`：`name` 是这一条发的人的名字（洗法同发的人的名字，没有的写号），`id` 是对方的号，不问 NapCat。和附加提示词拼成一段，放法同第 3 条：交以前找得到会话的（找过的、照规则接的白名单成员和陌生人，同「附加提示词」）先放，这一条开的轮就带上；终端管理员的私聊交了才找到会话，交了以后放，下一轮起带上。对方改了名才换。
6. **会话标题**（I-246，2026-11-17 项目主人验收第 15 条：im 网页「查看会话」写的是「未命名会话」）：场所会话造的时候写了 `titles: false`，核心不自动起标题；桥放第 2、5 条那一段时，同时经核心的 `session.set_meta {session, title}` 把标题设成群名、对方的名字。和上一次设的一样的不交（按会话记在内存里，桥重启以后再交一样的，核心照样什么都不记）；核心拒了的记 `WARN session title not set session=… reason=…`，下一次照样再交。支线不设。

**守着它的**：`tests/titled.rs`（真核心拉起真桥、假 NapCat 列的这个群叫「测试群」）：终端管理员 @ 她两次，两次请求的 system 一样、最后是那一段、只有一段，运行日志只有一行 `venue tail set`；终端管理员的私聊第二轮的 system 最后是对方的名字和号那一段（I-246，第一轮交了才找到会话、赶不上）；群的、私聊的会话日志第一条 `session.created` 都记着 `titles: false`（I-24），标题各设一次、是群名和对方的名字（I-246）；群里两条消息的格都带 `place`、第一条就有，私聊的不带（I-54）。`src/core/route/titled/tests.rs`：群名洗法、隔够了才再问、各群各算、0 是每次都问。`tests/group_renamed.rs`（I-361，假 QQ 端照 SnowLuma 记着一份不会自己变的群列表，`support/roster.rs`）：没有通知的，下一次问、后台页、`qq_contacts` 都是新名字；通知来了标题当场换、下一条带新的、不多问，到了再问的时候也不被慢一拍的列表盖回去，附加提示词还在；读不出名字的、别的群的不碰；现取不到的，知道的名字不丢也不换回老的，从没知道过的和列群照记着的。`onebot/renamed/tests.rs` 守着通知的认法，`onebot/wire/tests.rs` 守着列群的退路。`fields/tests.rs`：`place` 同 `name` 的洗法。工厂数据少了 `system/group.txt`、`system/private.txt` 当打包的错（`rules.rs` 抄出厂目录时一起抄）。

**给别的包调的方法**（O-42，2026-10-17 项目主人定：接入通讯平台 的新功能以后能做成单独的包装，扩展口分三步做，这是第一步；施工单「要拍板的」三条照推荐定：不挑动作、方法名带 `qq.`、`chat.venue` 照桥手里的表答）：别的包经核心的 `package.call` 调（核心 X-18：要声明 `packages.call`、人批过，只调得到对方清单 `[export]` 里的），核心反向发 `method.call {"method", "params", "from"}`。写给扩展包作者的约定在 `extending.md`。不占编号的几段同「提供者和不说话」。

1. **清单**：`[export] methods = ["chat.action", "chat.venue"]`。后台页的 `status`、`connection.token` 不进 `[export]`，只有人调得到。照旧经 `package.methods` 登记（「后台页」第 2 条），四个一起。
2. **交给谁答**：读的一头（`core/provider.rs`）认出方法是这两个的，照推送交给跟核心的那一头（`core/route/exports.rs`）：场所会话的表、机器人号的连接在那里。
3. **`chat.action {"action", "params"?, "bot"?}`**：替别的包调一个 OneBot 动作。
   - `action` 是小写字母、数字、`_`、`.`，1 到 64 个（NapCat 的扩展动作有 `.`、`_` 开头的）；`params` 不写、`null` 是 `{}`，写了要是对象；`bot` 不写、`null` 照这个平台连着的号里最小的那一个（同后台页的 `status`；I-70 上：不跨平台，平台照 `platform`，挂了几个平台又没写的拒 `bad_params`），写了要是号（整数，或者合 `Id` 写法的字，I-79）。写错的拒 `bad_params`（-32602），多写的格不管。
   - 不挑动作（施工单「要拍板的」第 1 条）：调得到的包是人批过 `packages.call` 的，批的时候就是在批「这个包能让 QQ 做事」。
   - 另起任务（`chores`，同平台工具），经那个号这时的连接调，等 `call_timeout_seconds`：NapCat 回了的（`status` 是 `ok` 还是 `failed` 都算）原样交回，拿掉桥自己编的 `echo`；没连着那个号、连接断了拒 `not_connected`，等不到拒 `unanswered`（都是 -32010，`message`、`data.reason` 是原因；核心转给调的包，`method_failed` 带 `data.message`、`data.code`）。
   - 运行日志：答了的 `INFO export action from=<包> action=<名字> retcode=…`；拒的 `INFO export action failed … why=…`、写错的 `INFO export action refused from=…`。不记参数、不记回答。
   - 她自己说的话不走这里：`chat.action` 发出去的消息不过出站链、不进出站队列、不记 `venue.delivered`，她不知道是她说的。要她知道的随出站挂接点（O-43）。
4. **`chat.venue {"session"}`**：回 `{"venue": "<场所编号>", "bot": <收进它的机器人号>}`，支线照它的群（同平台工具，O-36）；桥这一刻认不得的会话回 `{"venue": null}`：还没来过消息的群、封存了的支线（支线回完一轮就封存，桥不再记着它；别的包的工具只在那一轮里被调）。`session` 不是字的拒 `bad_params`。别的包提供的工具被调时核心交来的是会话编号，`venue.sessions` 只给平台桥（核心拉起的、清单写了平台的包），别的包问不到，由桥答。
5. **`chat.media {"session", "msg", "index"?}`**（I-39，2026-10-26 项目主人定偷表情包）：那个会话所在场所里平台编号是 `msg` 的那一条的第 `index` 样（不写是 1）图和来历。读参数：`session` 不空的字、`msg` 同平台工具的写法、`index` 正整数，写错的 `bad_params`；认会话、找那个号的连接当场办（`unknown_session`、`not_connected`），另起任务照取图工具取：`get_msg` 现认段、核归属（`miyu_im::media::owned`，和取图工具共用）、数第几样（`kept`）、只要照图取的（别的 `not_image`）、`image_max_mb` 上限、`get_image`。答 `{kind, data, name, origin}`：`origin` 的发的人、时间照 im 的聊天记录（`History::sender_of`，场所加编号查），没记下的照 QQ 回的号、名字和时间是 `null`。拒的另有 `not_found`（QQ 回失败、不在这个场所）、`no_item`、`unfetched`。运行日志 `INFO export media from=… msg=… index=…`，没成的 `export media failed … why=…`。

**守着它的**（`exports.rs`、`media_export.rs`（I-39：别的包取到一张图的字节和来历，五种拒）、`src/core/route/exports/tests.rs`、`exports/media/tests.rs`、`src/core/methods/tests.rs`、`settings.rs`、`backstage.rs`、`lanes.rs`）：参数怎么读（字符、长度、`params`、`bot` 的类型）；清单只导出这两个；登记四个方法。真核心拉起真桥、头照别的包的样子经 `package.call` 调：NapCat 没连着 `not_connected`；连上以后原样转过去、原样交回、没有 `echo`；写的动作、写了连着的号照转；不写参数的是 `{}`；NapCat 回失败也原样交回；写了没连着的号 `not_connected`；九种写错的 `bad_params`；`call_timeout_seconds` 改成 1 秒、NapCat 不回的 `unanswered`；运行日志有谁调了什么、没有参数里的数。拒的 `data.code` 写错的 -32602、别的 -32010。群会话照回场所和机器人号，支线还在回的时候照它的群，认不得的 `null`。读的一头只把这两个交给跟核心的那一头。

**挂接点**（O-43 上，2026-10-17 项目主人定：别的包能插进接入通讯平台 里面，先开进站、出站、QQ 事件、判断打分四处；施工单「要拍板的」两条照推荐定：照软件包列表找、不另外登记，`chat.hook.event` 原样交、不等回应）：别的包接进总线上的名字 `chat.hook`（清单 `plugs = ["chat.hook"]`，核心设计 67，施工 I-212；原来是导出 `chat.event` 这样的名字、照软件包列表找），登记名字底下约定的方法，桥在那一处经核心的 `bus.call {"name": "chat.hook", "package", "method": <短名>, "params"}` 调它（桥的清单 `capabilities` 有 `packages.call`）。写给作者的约定在 `extending.md` 第二条。O-43 上有找谁和 `chat.hook.event`，O-43 中有进站 `chat.hook.inbound`，O-43 下有出站 `chat.hook.outbound`，O-43 末有判断打分 `chat.hook.score`。不占编号的几段同「提供者和不说话」。

1. **找谁**（`core/hooks.rs`、`core/route/packages.rs`）：起来时订阅名下的场所会话以后（`revive`），订阅核心的 `bus` 流（`subscribe {"stream": "bus"}`，回应同 `bus.list`：`{"names": [{"name", "kind", "package", "ready", "methods"}]}`）：`name` 是 `chat.hook`、`kind` 是 `plugs` 的每一行，照 `methods`（那个包在这个名字底下已经登记上的方法的短名）记下谁挂在桥认的哪几处；程序没在跑的没有登记着的方法，不算。运行日志一行 `INFO hooks learned count=…`。之后推来的 `bus.changed`（整份名字）照换，挂的变了记 `INFO hooks changed count=…`；掉了队（`resync`，`stream` 是 `bus`）重新订阅。回应和推送走两条路：回应晚到、这次订阅以后推来过的，照推来的那一份（`core/hooks/follow.rs`）。核心拒了订阅的记一行 `WARN bus not followed why=…`，照没有挂接点跑。几个包挂在同一处的照包的编号排。施工 I-212 以前订阅的是 `packages`、照 `export.methods` 和 `status` 认。
2. **`chat.hook.event`**：读 NapCat 的那一头（`listen/connection.rs`）收到 `post_type` 是 `notice`、`request`、带得出 `self_id` 的一帧，在认它以前原样交给挂在这里的每一个包：`bus.call {"name": "chat.hook", "package", "method": "event", "params": {"bot", "event": <原样>}}`，各起一个小任务发，不等回应、不看回答，到别的包那里的先后不保证（核心也各自转）；桥自己照旧认、照旧办。核心拒了的、别的包答错的（回应带拒绝）记一行 `WARN hook failed package=… point=chat.hook.event why=…`。没有挂的什么都不做。I-96（发布前第二轮审查 I2-5）起每件最多等 `hook_millis`（同 `chat.hook.inbound`，过了记 `why=timeout`），同时最多 64 件在等，满了的这一件不交、记 `why=busy`。
3. **`chat.hook.inbound`**（O-43 中，2026-10-17；施工单「要拍板的」四条照推荐定：只问群消息、终端管理员的意见不算、直接回不越过进站链、照先后排队）：群里一条人说的话核心记下以后（有序号的；被拒的不问）、判以前（`core/route/steering.rs`），问挂在这里的每一个包：`{"venue", "bot", "msg": <平台编号，字>, "sender": {"id": "qq:<号>", "name"}, "text": <交给核心的正文>, "mentions_me", "quotes_me", "media"}`（`media` 施工 O-52：带的东西照先后 `{index, kind, id, name?, size?}`，`extending.md` 第二条）。
   - 并着问，每个最多等 `bridge.json` 的 `hook_millis`（出厂 1500 毫秒，`core/hooks.rs` 的 `Hooks::inbound`）。回 `{"route": "pass" | "record" | "reply"}`；等不到的、核心拒了的、`route` 认不出的照 `pass`，记一行 `WARN hook failed package=… point=chat.hook.inbound why=…`（`timeout`、核心的原因、`bad_answer`）。几个包的意见取最重的：`record` 盖 `reply` 盖 `pass`，一样重的照编号取头一个。
   - 问的时候跟核心的那一头不等：另起任务问，排进一条照先后交回的队（`steering`），交回来的照先后判，一条慢的不会让后面的抢到前面。没挂的、队里也没有排着的当场判，和没有挂接点时一样；挂的没了、队里还排着的也排进去。重发的（第 8 条）照记下那一刻看（问的这段时间投影会补上它，`Route::known`）。
   - 照意见改判断（`called.rs` 的 `steer`）：`record` 改成只记下，发的人是终端管理员的不改（出错的包挡不住终端管理员）；`reply` 改成回，只在进站链放行了的时候（限流、睡觉、`allow = false` 的群在进站链就只记下了，越不过去；放行了、额度满了的只有不受限流的白名单成员，照他们的豁免回；不问判官）；`pass`、改不了的不动。改了的 `ext.im.chat.decided` 多一格 `hook: {"package", "route"}`。
   - 私聊不问：只有终端管理员、白名单成员私聊得了，`every-message` 本来每条都回。
4. **`chat.hook.outbound`**（O-43 下，2026-10-17；施工单「要拍板的」三条照推荐定：放在出站链以前、照包的编号接力、不发的不退信）：她的一段话（群里主线、支线，私聊；补发的也是）这一轮没说不说话（`skip_reply` 的照旧不发、不问）、过出站链以前（`core/route/voicing.rs`），照包的编号一个接一个问挂在这里的包：`{"venue", "bot", "text": <她这一段的原话，前一个包换过的照换过的>}`。
   - 回 `{"text": <不空的字>}` 换成它、交给下一个包；`{"drop": true}` 不发、不再问后面的；`{}` 照原样。每个最多等 `hook_millis`；等不到的、核心拒了的、写法不对的（`text` 是空的、不是字，`drop` 不是 `true`，两格都写）照原样，记一行 `WARN hook failed package=… point=chat.hook.outbound why=…`。
   - 换过的照常过出站链（清理、去重、引用和 @、拆段）、入队、发；不发的记一行 `INFO reply dropped why=hooked package=…`（不记原文），不退信：是别的包的意思，她看到的是自己说过的话。
   - 问的时候跟核心的那一头不等：另起任务问，排进一条照先后交回的队（`voicing`），交回来的照先后过链、入队；出站链要的情形（这一回合发过的、去重）在交回来以后才算，排着的前一段入队了，后一段照它去重。没挂的、队里也没有排着的当场过链；不知道发到哪的当场办（记一行、不发）。
   - 命令回执、限流的提示不问：不是她说的话。
5. **`chat.hook.score`**（O-43 末，2026-10-17；施工单「要拍板的」两条照推荐定：加分夹到 -1 到 1、在问判官的任务里问）：要判官打分的那一条（`Mode::Reply`；只查违规的不问），判官答了、读出来了以后，同一个问判官的任务里（`core/route/judges.rs`，跟核心的那一头不等）并着问挂在这里的包：`{"venue", "msg": <平台编号，字>, "conditions": [{"kind", "bonus"}], "scores": [五维], "should_reply", "to_bot"}`（条件照判断里 `conditions` 的写法）。
   - 回 `{"bonus": <数>}`：每个夹到 -1 到 1，几个包加起来再夹一次（门槛是 0 到 1 左右的数，夹住免得一个包把判断整个改掉）。每个最多等 `hook_millis`；等不到的、核心拒了的、`bonus` 不是有限的数的照 0，记一行 `WARN hook failed package=… point=chat.hook.score why=…`。
   - 算分照旧（`score`），再用群聊内核的 `nudged` 加进去：加进 `bonus`、重算 `total`（不低于 0）和 `reply`（不低于门槛，或者违规够重；违规够重的减不掉）；门槛、修正不动。判断的 `score` 多一格 `hooked: {"bonus", "packages"}`（给了不是 0 的才写）。
   - 判官判不了的（等不到、读不出）不问：没有分可加。

**守着它的**（`src/core/hooks/tests.rs`、`hooks.rs`、`steering.rs`、`src/core/route/body/tests.rs`）：接进 `chat.hook`、登记了桥认的方法的才算挂上，没登记的（没在跑）、别的名字的、没有编号的不算，照编号排。真核心拉起真桥，管理员家目录里另装两个测试包（`miyu-im-test-hook`，`tests/support/hooked.rs`）：导出 `chat.hook.event` 的收到通知、请求原样（带 `from: "im"`），消息不交；只导出别的方法的不收；推来的一项只换那一个包（停了、卸了、不导出了的拿掉）；桥起来时还关着、之后才打开的测试包照推来的 `package.changed` 挂上。进站（O-43 中）：意见取最重的、`route` 的写法；判断写 `hook`、没改的不带。真核心拉起真桥：回 `record` 的别人 @ 她只记下、判断写 `hook`，终端管理员 @ 她照回、不写；问的参数一格一格对；回 `reply` 的随口一句也直接回、不问判官，两个包都问了；`record` 盖 `reply`；本来就回的不写 `hook`；回得不对的照常、记 `why=bad_answer`；限流满了 `reply` 越不过去；不回的等满 1.5 秒照常、运行日志记 `why=timeout`。出站（O-43 下，`voicing.rs`）：回答的几种写法；换字的群里、私聊都照换的发，问的参数对；两个包接力，后一个拿到的是换过的；不发的不发、记 `why=hooked`、不记原文；写法不对的照原样、记 `why=bad_answer`；不回的等满 1.5 秒照原样发、记 `why=timeout`。打分（O-43 末，`scoring.rs`、群聊内核的 `chatty/score/tests.rs`）：几个包的加分加起来、夹到 -1 到 1、记谁给了；`nudged` 加进 `bonus`、重算 `total` 和 `reply`，减到 0 以下的当 0，只查违规的、0 的原样，违规够重的减不掉；判官说不回、包加 1 回了，`score` 写 `hooked`、`bonus` 算进去，问的参数一格一格对；判官说回、包减 1 不回；包给 0 的不写 `hooked`；只查违规的不问包。几个包每个先夹到 -1 到 1 再加（给 5、给 -1 的抵成 0）。

### 二、设置和状态（O-28 下）

接入通讯平台 的设置和状态在网页「软件后台」里它自己的页面（第一条「后台页」），`miyu im web`（O-28 补，跑 `miyu web --package im`）、`miyu web --package im` 直达；`miyu im start`、`status` 末尾也这样说（`status/page`，O-28 补）。桥自己起的网页（O-16 起的 WebUI：`im.web` 端口、自己的登录和一次性码、`/status`、`/token`、`/apply`、`/human`、`/ws` 转给核心、页面文件、原来开它的 `miyu im web`）随 O-28（下）去掉：网页软件能显示后台页以后，一处登录、一处显示就够了，不另开端口、不另记一套登录（2026-10-10 项目主人定，`18-通讯平台.md` 第三节）。共用的底子 `miyu-webserve`（`webserve.md`）留给网页软件，桥只用它照终端的样子连核心（第一条「施工时定的」第 166 条）。
