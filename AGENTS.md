# Ectropy

开工与交付或关闭 Issue 前须先阅读 [PerishLab delivery governance](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)；该文档拥有全组织通用的 Issue、pull-request 与验收策略，本文件仅定义 Ectropy 仓库自身约束，不复写组织级规范。

## Question

传统代码检查依赖目标语言编译器、JVM 或外部工具链，或允许通过 warning 与局部豁免绕过规则，从而将结构复杂度膨胀、复合命名漂移与未解析盲区（unread terrain）的审查成本转嫁给人工评审与下游仓库。Ectropy 探索以自包含的 grammar-first 解析基底与统一语言无关 structure tree，在不依赖外部工具链的前提下提供纯错误（errors-only）、确定性、覆盖完备的仓库结构与词汇校验。

## Responsibility

本仓库自举受自身律法约束，维护单一依赖方向（`cli -> kernel -> grammar`）的三 crate Rust workspace：

- `crates/grammar`：持有解析基底与内嵌 `.g4` 语法资源，产出 concrete tree，不依赖 ANTLR、JVM 或目标语言工具链。
- `crates/kernel`：将 concrete tree 提升为共享 structure tree，托管各语言薄适配器（adapter）并执行语言无关律法检查。
- `crates/cli`：负责命令行入口（`ectropy`）、确定性报告输出、law catalog（`ectropy law`）、code-addressed `cookbook`、stable `skill` 管理及可选 Locus 观测接入。

## Invariants

- **纯错误与完备覆盖**：所有发现均为错误；exit `0` 仅表示 `clean`，exit `1` 表示存在 findings，exit `2` 表示配置无效、源码不可读或未解析等操作错误。`coverage` 不允许任何边界豁免，未解析区域或未扫描源码禁止产出 `clean`；输出排序与摘要严格确定。
- **KISS 与具体律法**：KISS 拒绝匿名模型（anonymous models）；每条具体律法对应单一可机械观测的投影，`kiss` 绝不作为 finding 或 suppression 标签。
- **Single-word（`word`）律法**：每个命名必须是所属语言命名空间内的单个词汇原子（vocabulary atom），跟随命名所有权（name ownership）而非表面拼写；`word` 不允许任何边界豁免、开关或白名单，根域词汇 `terms` 的校验与用法以 `DESIGN.md` 为准。
- **深度与注释约束**：代码 block depth <= 4，声明模块根下 path depth <= 3，超深前必须扁平化（flatten）。默认禁止注释（`comment`），解释应沉淀至命名、测试、词汇表或已准入文档；边界豁免统一声明于 `plumb.toml [ectropy]`（或过渡性遗留 `ectropy.toml`）。
- **架构与扩展约束**：严格维持 `cli -> kernel -> grammar` 单向依赖，禁止新增 plugin crate 或动态 adapter ABI；不得绕过 [DESIGN.md](DESIGN.md) 定义的 structure-tree 与 adapter 契约；新增语言只能以现有 crate 内的语法资源与命名空间数据接入。
- **分支与提交门禁**：严禁在 `main` 分支直接提交，须先建分支再提交；guard hooks 由 `plumb configuration install` 安装，提交须携带 staged-tree Guard 证明，`plumb land` 为唯一合入权威。
- **发布资产与 Depot 托管**：`plumb` 负责仓库治理、版本标记与合入，`wharf` 负责构建、绑定与分发（不在此复写发布流程或 changelog 形态）；仓库内不存放 workflow、release notes 或 skill，每个 stable 的 release notes 与 skill 独立编写并通过 `--dir` 交存 Depot，仅以 Depot 现行代际为唯一来源。

## Non-goals

- 不编译目标语言，不依赖 ANTLR、JVM 或外部语言工具链做语义校验或跨符号解析。
- 不充当可绕过的建议型 linter（不输出 warning，不支持 `kiss` 压制，不支持 `word`、`coverage`、`ban`、`grant`、`reach` 的边界豁免）。
- 不复制组织级交付治理规则，不接管属于 `plumb` 的仓库治理/合入职责或属于 `wharf` 的构建分发职责。
- 不在 minor/patch 间冻结语法覆盖边界（已知解析欠述显式记录于 [DESIGN.md](DESIGN.md) 的 `Stability boundary` 章节）。

## Authorities

- **结构与契约规范**：[DESIGN.md](DESIGN.md) 拥有 structure-tree 与 adapter 契约、Constitution、root `terms` 校验规则、配置方言及稳定性边界声明。
- **治理与策略配置**：`plumb.toml`（含 `[layout]`、`[identity]`、`[release]` 及 `[ectropy]` 叠加声明，或过渡性遗留 `ectropy.toml`），叠加于 Plumb Depot 配置之上；偏离基准处由 `plumb doctor` 记为 `noted`。
- **源码与 CLI 面**：`Cargo.toml`、`crates/grammar/`、`crates/kernel/`、`crates/cli/`（含 `ectropy` 子命令 `shape`、`vocabulary`、`law`、`cookbook`、`skill`）。
- **运行观测状态**：可选 Locus 观测配置读取自 Ectropy data home 下 `config.toml` 的 `[locus]` 段（或环境变量 `LOCUS_API` 与 `LOCUS_API_KEY_FILE`），持久化队列位于该 data home 下的 `state/locus` 与 `state/locus.https/ectropy`。

## Verification

- `plumb doctor .`：校验仓库骨架、文档合规与布局；须确认零 `out of true`、零 `unknown to the skeleton`、零 `document.charter-skeleton` 与 `document.unstructured-whitelist` 发现。
- `plumb guard .`：执行 pre-commit staged-tree 门禁证明。
- `ectropy .`、`ectropy law`、`ectropy shape .`、`ectropy vocabulary .`：验证自举结构与词汇律法检查，无违规时 `ectropy .` 退出 `0` 并输出 `clean`。

## Exit

- **Split**：仅当语言无关律法内核与具体解析基底在发布周期或依赖边界上不可共存且已先修订 `DESIGN.md` 契约时，方可评估拆分 crate；在此之前禁止新增 plugin crate。
- **Fuse**：若上游 `plumb` 完全吸收结构与词汇校验原语且不再需要独立 CLI 与发布渠道，则将其能力并入 `plumb` 并移交 Depot 存量 skill 与 release 资产。
- **Retire**：当所有受管 PerishLab 仓库均迁离当前结构与词汇宪法或由后继校验器完全替代其 CLI 与稳定契约时，按 `plumb` 与 `wharf` 发布归档流程退役本仓库。
