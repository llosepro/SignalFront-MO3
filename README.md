# SignalFront MO3

《心灵终结》3.3.6 的非官方引擎适配版，重点改进局域网双人合作战役和房间界面。

**原版引擎 [VERA20K](https://github.com/YuriPlanet/vera20k) 的作者是 Halvor Nikolai Rusten。** 感谢原作者和 [VERA20K 全体贡献者](https://github.com/YuriPlanet/vera20k/graphs/contributors)。MO3 修改版由 [llosepro](https://github.com/llosepro) 维护，与上游、EA 和心灵终结团队无官方隶属关系。

## 合作战役

1. 两位玩家准备相同版本的客户端和游戏数据，进入局域网房间。
2. 房主选择合作战役和难度。客户端从本地 `INI/MentalOmegaMaps.ini` 读取任务，过滤单人战役。3.3.6 的测试目录可识别盟军、苏军和厄普西隆各 12 关。
3. 两名玩家进入合作席位后，客户端锁定同一队伍和各自的出生点。房主和队友分别使用 1、2 号位，无需手动分队。

本次修改还缩短了进入房间时右侧面板的过渡。已做本地模拟加入和席位冲突检查，双机完整通关尚未验证。

## Windows x64 构建

需要 Git、Rust 稳定版（MSVC）、Visual Studio C++ 桌面开发工具、Windows SDK 和 Python 3.12。请克隆仓库，在仓库根目录用 PowerShell 运行以下命令。

```powershell
$env:CARGO_PROFILE_FAST_OPT_LEVEL = '1'
$env:CARGO_PROFILE_FAST_DEBUG = '0'
./scripts/prepare.ps1
python -m tools.cargo_run -- build --bin vera20k --profile fast
```

构建目标沿用上游内部标识。将输出目录中 `fast/vera20k.exe` 复制为 `SignalFront.exe`，在启动工作目录创建 `VERA.INI`，将示例路径改为本机已配好原版数据的 MO3 目录。

```ini
[Paths]
GameDir=D:\Games\Mental Omega
```

请自行准备《红色警戒 2》《尤里的复仇》与《心灵终结》数据。仓库不提供这些游戏的安装文件、战役包或音乐。

## 构建资源

首次构建前，准备脚本从 [原项目的固定版本](https://github.com/YuriPlanet/vera20k/tree/c8d41391a83e91e8960efb060bab48d730949993) 读取字体、地形、示例地图和界面资源，并按 [清单](scripts/assets.json) 核对 SHA-256。桌面标识由脚本在本地绘制。已下载该版本源码时，可以用 `./scripts/prepare.ps1 -UpstreamPath D:\src\upstream` 离线准备资源。

此仓库面向 Windows 桌面版。未收录上游大型回归测试数据、存档样本和发布流水线。更新器的本地 TLS 测试默认跳过，单独运行时须通过 `SF_TEST_CERT_FILE` 和 `SF_TEST_KEY_FILE` 指定测试证书和密钥文件。

## 源码与许可

此仓库从本地修改版源码快照整理，保留上游的 [GPLv3 许可](LICENSE-GPL)、[版权与品牌声明](LEGAL.md) 和 [第三方许可](LICENSES)。原始提交历史可查阅上游仓库。感谢 Ares Contributors、Phobos Developers 和 Kratos Authors。

合作任务读取逻辑见 [mo_coop.rs](src/app/maps/mo_coop.rs)，合作席位规则见 [cooperative.rs](src/app/frontend/skirmish_session/cooperative.rs)。
