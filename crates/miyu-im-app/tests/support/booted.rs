//! 在测试的数据根上起核心（施工 I-286 从 `mod.rs` 挪出来）：起一次的参数留着（[`Boot`]），停了能照同样的参数在同一个数据根上再起
//! （[`super::Home::restart_core`]）。核心 CS-9 起停会话就是核心要停了，之后造会话一律 `session_stopped`：要「像核心重启过」
//! 的测试得真的换一个核心。

use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::task::JoinHandle;

use miyu_endpoint::Core;
use miyu_endpoint::config::{Config, Environment};
use miyu_endpoint::extensions::Timing;
use miyu_session::Models;
use miyu_store::resources::ResourceRoot;
use miyu_store::root::DataRoot;
use miyu_tool::Catalog;

/// 起核心的参数：请求模型照 `models`，资源目录是 `shipped`，`extensions` 有的照它等、退避并照开关拉起扩展，工具目录是 `catalog`。
#[derive(Clone)]
pub struct Boot {
    pub models: Arc<dyn Models>,
    pub shipped: PathBuf,
    pub extensions: Option<Timing>,
    pub catalog: Catalog,
}

/// 照 `boot` 在数据根 `root` 上起一个核心（系统配置、密钥文件要已经写好）：交回核心和在套接字上等连接的任务。配置清单照真核心
/// 起来时那样拼进出厂的包的配置项（`Packaged`，施工 O-20：`onebot.*` 在桥的清单里）。
pub fn boot(root: &DataRoot, boot: &Boot) -> (Arc<Core>, JoinHandle<Infallible>) {
    let dirs = miyu_ipc::Dirs {
        runtime_dir: None,
        ..miyu_ipc::Dirs::current()
    };
    let opened = miyu_ipc::open(root, &dirs).expect("起得来");
    let shipped = ResourceRoot::at(boot.shipped.clone());
    // 系统加装那一层（核心 SD-1）测试里没有。
    let mut found = miyu_endpoint::packages::load(&shipped, root, Vec::new());
    let packaged = miyu_core::settings::Packaged::of(&mut found);
    let config = Config::load(root, None, packaged.all(), Environment::of(&[]));
    let core = Arc::new(
        Core::new(
            root.clone(),
            shipped,
            Arc::clone(&boot.models),
            boot.catalog.clone(),
            None,
            opened.token.clone(),
        )
        .with_config(config)
        .with_packages(found)
        .with_extension_timing(boot.extensions.unwrap_or_default()),
    );
    if boot.extensions.is_some() {
        core.start_extensions();
    }
    // 定时照真的钟到点（施工 I-89：看一眼的定时要真的推 `schedule.fired`），同生产里核心起来时开。
    core.start_schedules();
    let running = tokio::spawn(miyu_endpoint::run(opened.listener, Arc::clone(&core)));
    (core, running)
}
