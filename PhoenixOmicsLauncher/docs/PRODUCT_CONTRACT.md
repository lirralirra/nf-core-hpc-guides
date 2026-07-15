# Ginger Island Product Contract

本文档记录 Ginger Island 不得因局部修改而意外改变的产品规则。最新的用户明确要求优先；有意修改本契约时，必须同步更新 `DECISIONS.md` 和回归测试。运行中发现的故障类别、自动处理边界与用户操作记录在 `RUNTIME_TROUBLESHOOTING.md`，每次端到端测试发现新问题时必须同步更新。发布前必须满足 `DELIVERY_ACCEPTANCE.md`，其中的端到端记录不得把进行中项目写为完成。

## 规则级别

- **Invariant**：未经用户明确同意不能改变。
- **Accepted**：已经确定的产品方向；改变时必须记录原因。
- **Open**：仍在讨论，不得擅自当成已确定需求。

## Product Invariants

### 1. 项目创建与 SSH

- Project 首先创建在用户选择的 local parent folder；这是真实、完整的 local project，不是临时 draft。
- SSH 未验证时，用户仍可完成 Setup（含 pipeline settings confirmation）、Inputs validation 和 Create project。
- SSH 未验证时，Create project 显示非阻塞提醒；Upload、Run 和 remote sync 必须明确不可用并说明原因。
- 已存在的 local project 可以离线查看和修改，连接恢复后再同步到同一个 `/hpcfs` project。
- Pipeline preparation、Pilot run、Full run、Resume 和 Stop 等远程操作在 SSH 不可用时不得假装成功；界面必须说明阻塞原因。
- SSH 断开不得删除或破坏 Local project 和已有运行记录。
- 短暂 SSH transport failure 不得把正在运行或准备中的工作误报为失败；自动查询保留最后确认状态并有限重试。任何有副作用的远程操作都不得自动重放。

### 2. HPC 身份与路径

- SSH 检测到的 Phoenix user ID 必须用于建议默认路径，不能保留示例 ID。
- HPC parent folder 和 run folder name 必须可编辑。
- Local parent folder 和 HPC parent folder 是两个明确、可编辑的位置。
- Project 首先在 Local 创建，随后上传到 `/hpcfs/users/{检测到的用户ID}/GingerIsland/projects/...`。
- 不使用 `/scratchdata1`。真实完成项目中的该路径是错误且多余的镜像路径，会造成混淆；App 不得检测、展示、生成、绑定或建议它。
- Nextflow `work/` 和完整 results 使用当前 project 的 `/hpcfs` run folder；可复用 runtime、workflow bundles 和 container cache 使用当前 Phoenix 用户的共享 `GingerIsland/environment`。
- `p2share` 暂不接入 App，不参与 Create、Open、Upload、Run、reference selection 或结果同步；未来需要时作为独立功能重新设计。
- 用户 ID、HPC parent folder 或 run folder name 改变后，旧的 destination confirmation 必须立即失效。
- 确认按钮必须按当前 reviewed block 显示动作与结果，例如 `Confirm project info` -> `Project info confirmed`；改变 SSH identity、HPC parent 或 run folder 后结果立即失效。

### 3. 输入验证

- FASTQ、samplesheet、reference FASTA 和 annotation 必须作为同一个输入集合进行 review。
- 扫描结果必须显示 sample 数、完整 R1/R2 pair 数和 FASTQ 文件数。
- sample 列表默认只显示少量项目，并允许展开全部，不能让大量样本挤坏页面。
- duplicate sample IDs、不完整 read pairs、无效 reference/annotation 或不兼容组合必须明确阻塞确认。
- samplesheet 只能在用户执行 `Validate files & generate samplesheet` 后生成。
- 改变 FASTQ folder、reference、annotation 或 samplesheet 后，旧的 input validation 和 input confirmation 必须失效。
- CUT&RUN 选择 no spike-in 时，不需要 spike-in FASTA，也不能因此阻塞创建。
- 一个 reviewed step 末尾只保留一个明确确认；解释和格式规则放入 `i` 信息提示。

### 4. Pipeline 配置

- Pipeline settings 必须始终可见，直接位于 Project setup 的 Choose analysis 下方，不通过 Hide settings 或独立 Configure 页面隐藏主要设置。
- 修改任何会改变运行结果的 pipeline setting 后，旧的 pipeline confirmation 必须失效。
- 已确认的 inputs 和 settings 必须准确写入生成的项目文件，不能只保存在前端状态中。
- 当前只准备和运行 RNA-seq 3.26.0 与 CUT&RUN 3.2.2；未来 pipeline 不在 Prerequisites 中显示。
- UI 只展示一个属于当前 Phoenix user 的 `HPC environment`。该区检查所有受支持 pipeline 所需的固定 Nextflow modules、Apptainer 与 nf-core tools，并显示检测到的版本；container images 与 workflow/config bundle 属于按 `pipeline + pinned version` 隔离的 Pipeline environment，可跨项目复用，不属于某个 project attempt。
- Environment 未 Ready 时，全局只显示一个一致的可点击状态 band，并导航到 Prerequisites；Check environment 与 Prepare pipeline 只在 Prerequisites 中出现。用户可以不执行并继续创建 Local project，但 Pilot/Full run 必须阻止提交，且不得暗中触发准备。
- Environment 仅决定远程 job 能否实际执行；不得阻塞 Setup、Inputs validation、Local create 或 Upload。
- Prepare pipeline 只在登录节点使用官方 `nf-core pipelines download` 下载固定版本的 workflow、configs 和 Apptainer image cache；可以使用 `-preview`，但不得启动 nf-core task 或运行 sample。
- `Prepare pipeline` 是唯一用户可见 pipeline action：在登录节点下载固定离线 bundle/config/image cache，并以 `nextflow -offline -preview` 验证本地 workflow/config 可解析；不得提交 nf-core test profile 到计算节点，因为其默认测试输入是网络 URL。
- 真实输入、容器执行和资源验证属于 Project-level Check project 或可选 Pilot run。
- Prepare pipeline 所需镜像数量不设人为上限；下载完成的 cache 必须复用。未知、quota/space 或权限错误立即停止；不得猜测性修改、删除 cache 或宣称修复成功。
- 一次成功的 pipeline preparation 按 Phoenix user、pipeline 和固定 version 复用。后续项目不自动重复准备；用户可在 Prerequisites 手动刷新状态。新 version 是独立 bundle，用户自行选择是否 Prepare pipeline。
- 准备的详细自动诊断不进入 project history，只保存可复用 environment 的最终状态和固定 preparation log。
- Environment UI 必须先显示共享 HPC runtime，再显示固定版本的 pipeline bundles；不得在 HPC environment 中显示 image preparation，也不得把每个 pipeline 伪装成完全独立的 HPC environment。Prepare pipeline 进行时显示 workflow/config/image 的当前检查或下载项。
- CUT&RUN 默认使用 CPM，且无 spike-in FASTA 时不得阻塞。只有用户明确选择 Spike-in normalisation 才要求匹配的 spike-in FASTA。
- CUT&RUN duplicate handling 必须明确记录为 `controls only`（nf-core 默认）或 `targets + controls`（生成 `dedup_target_reads: true`）；不得自动改变 target deduplication。
- CUT&RUN 选择 MACS2 时，App 从已验证、未压缩的 reference FASTA 计算并写入 `macs_gsize`。UI 使用 `MACS2 genome size`，不要求研究者另行寻找 effective genome size；该数值是 assembly-length estimate，不声称为 mappability-adjusted effective size。
- 生成的 CUT&RUN config 必须对 annotation BED 与 BAM index 使用 CSI（`tabix -C`、`samtools index -c`），以支持大于 TBI 512 Mb 坐标上限的大型植物染色体；该兼容规则不改变用户的科学 settings。

### 5. 项目文件与复现

- Local project 创建后必须包含 samplesheet、nf-core parameters、Nextflow config、launch/submit scripts 和项目 manifest。
- `params.yaml`、`nextflow.config`、`run.sh`、submit script 以及自动生成的 override config 必须能在 Run files 中 review。
- App 不得在没有可见记录的情况下静默改变已经创建项目的科学输入或 pipeline 参数。
- Project 不采用 frozen/revised-project 模型。改变 FASTQ、samplesheet、reference、annotation 或科学参数时，在同一 project 中使相关 confirmation 失效、记录配置变化，并由新的 run attempt 使用新配置。
- Upload 将确认过的 Local project 文件同步到对应 `/hpcfs` project；上传失败不得破坏 Local project。
- 运行期间产生的有效配置变化和轻量结果可从 `/hpcfs` 同步回同一个 Local project，并保留 change/attempt record。
- FASTQ、BAM、Nextflow `work/`、container images 和 pipeline runtime 不作为普通 project sync 内容下载到 Local。
- Results 页面先检查远端实际存在的输出组和大小。默认只选择轻量、可复现的 reports/run metadata、result tables 和（存在时）peak calls；coverage tracks 与 BAM/CRAM alignments 必须由用户明确勾选后才会下载。
- CUT&RUN 的 Project report 必须标明此 project 的 target duplicate handling；当下载到 target dedup flagstats 时，按 sample 显示 `deduplicated fragments`（paired-end total reads / 2），不得用含义含混的 `unique reads` 混合 read、pair 与 fragment。
- 运行时修复、资源调整和 Resume 属于新的 run attempt，不要求复制整个科学项目。

### 6. 运行与修复

- Full run 是 Run 页面的主要操作。
- Stop 和 Resume 必须在状态允许时出现，不能因页面重排被删除。
- 失败后允许 review/edit 运行文件，并以新的 attempt Resume 或 Restart。
- 自动修复只能应用已知、有限、可解释的基础设施或资源修复。
- Run 页面不提供 Pipeline verification；该操作只在 Prerequisites 中。Run 页保留 Check project、Pilot 和 Full run。
- `Check project` 为可选检测，只读取当前项目状态；不能静默修改文件。已知文件修复显示 `Apply fixes & recheck`，由用户确认后执行。
- Pilot run 使用真实项目输入，必须保留正式记录，包括所选 sample、有效配置、pipeline/version、结果、trace/resource summary，以及应用到 Full run 的修改。
- Pilot 的记录以结构化结果和关键变化为主，不需要复制每一行 console output 到 project history；原始日志仍可在对应 HPC run 中查看。
- Full run、Resume 和 Restart 必须保留各自的运行记录和最终配置。
- 自动修复不得改变样本、reference、annotation 或生物学分析选择。
- `maxRetries = 10` 是每个 process 的失败重试上限，不是必须重试十次。达到资源上限、quota、输入错误或未知错误时立即停止。
- Full run 对明确识别的 OOM 和 walltime 只重试失败 task，并按 `task.attempt` 自动增加 memory/time；单 task 受 350 GB memory 与 168 h walltime 上限约束。若 driver 已退出，则从同一 work/cache Resume。
- Full run 对缺少固定版本 pipeline/image 或 Apptainer module 设置自动修复并 Resume。
- PATH、cache、workdir、script 和其他需要改文件的问题必须显示 `Apply fix & resume`，用户点击后才执行。
- 未知错误必须停止，不得猜测性修改脚本或持续重试。
- HPC storage quota 是外部分配，App 不能扩大或宣称已经修复 quota。
- Quota/space 不足时可以检测、估算、提醒和建议安全位置，但不得自动删除 `work/`、results、inputs、indexes 或其他用户文件。
- 因 quota 中断的运行，在空间问题由用户解决或明确选择新位置前不得自动 Resume。
- 无法安全修复的问题必须停止并报告，不能无限重试或伪装通过。
- 自动修改和自动删除只能发生在当前项目已确认的 HPC run folder 内。
- 执行前必须解析并验证真实路径仍位于该 run folder 下；`..`、绝对路径跳转和 symlink 越界必须拒绝。
- 不得自动修改或删除用户 Home、其他项目、共享目录、全局 Nextflow/Apptainer 配置或用户 shell profile。
- 即使位于当前 run folder，inputs、reference、annotation、results 和可用于 Resume 的 `work/` 也不得作为普通临时文件自动删除。
- 自动环境准备只可写入当前 Phoenix 用户 `/hpcfs/users/{ID}/GingerIsland/environment`。共享 cache 位于 `cache/`，固定 workflow/config 位于 `bundles/{pipeline}/{version}`。
- 不自动升级到 latest，不删除其他版本或其他 pipeline 的环境。

### 7. 资源与调度

- 并发内存规划预算默认 350 GB。
- `maxForks` 只限制单个 Nextflow process 的并发 task 数，不是整个 workflow 的 job 总数。
- 每个 process 的建议值同时受 memory、CPU 与上限 10 约束；例如 150 GB -> 2，70 GB -> 5，10 GB -> 最多 10。
- App 不硬编码全局 `queueSize` 或 `submitRateLimit`；使用 Nextflow/SLURM 正常调度。

### 8. Phoenix Offline Boundary

- 所有提交到 Phoenix SLURM 计算节点的 Nextflow 命令必须同时设置 `NXF_OFFLINE=true` 并使用 `-offline`，包括 Pilot、Full run、Resume 和 Restart。
- 每个 SLURM 脚本必须以 `SLURM_SUBMIT_DIR` 解析项目根目录；不得依赖 `$0`，因为 Slurm 会从临时 spool 路径执行 batch script。
- 不得让计算节点下载 pipeline、Nextflow plugin 或远端 nf-core config；这些依赖必须先存在于对应用户、pipeline、固定版本的 environment cache 中。
- `Prepare pipeline` 只在登录节点执行。首次准备使用官方 `nf-core pipelines download` 拉取固定版本 workflow、configs、必要 plugin 与 Apptainer images；随后从固定 workflow 建立该 bundle 的 required-image manifest，并补齐、校验清单中的每张镜像。
- `Pipeline ready` 必须同时代表固定 workflow、required-image manifest 和清单中每张 Apptainer image 都存在。不得仅因共享 cache 中存在任意镜像而显示 Ready。
- 若登录节点也不可联网，App 必须报告环境无法准备，并要求管理员预装或用户提供已缓存的固定版本依赖；不得在计算节点尝试联网作为替代。

### 9. UI

- 研究人员页面保持简洁，只直接显示标签、结果、错误、状态和动作。
- 可选说明、原因和格式帮助放在 `i` 信息提示中。
- 层级清楚优先于装饰；避免过多粗体、过小字体和单一沉重色彩。
- 主要任务按钮可以稍大，但不整行铺满；页面前进/后退按钮保持紧凑并位于内容底部。
- 可操作按钮必须有明显的可点击感；完成后必须有状态变化，不能让 toolbar command 看起来永久选中。
- 文本、按钮和步骤标签必须适应内容长度，不能因固定窄宽度出现不必要换行或遮挡。
- 已检测到的 HPC 路径是操作记录的一部分，必须完整显示或自然换行，不能以省略号代替末尾目录。
- 全局样式通过共享 tokens/components 修改，避免针对单张截图堆叠局部补丁。
- Brand 打开只含 Recent projects 的安静首页；顶部 `All Projects` 打开项目管理页，不直接弹出普通文件夹选择器。外部文件夹导入只在管理页提供，并且必须通过 Ginger Island manifest 校验。
- 首页不显示 SSH 或 Environment 准备提醒；其他 workflow/management 页面在 Environment 未 Ready 时只显示一个浅色、整条可点击的 `Environment not ready · Go to Prerequisites` band。
- Prerequisites 页面也不显示 Environment band，因为该页面本身就是环境处理目标；band 只出现在其他 workflow/management 页面并保持内容居中。
- Desktop App 启动始终进入 Recent projects 首页；只有显式 New project 或 Open project 才进入 Project setup。
- Project setup 分为 Choose analysis（紧跟 pipeline settings confirmation）、Project info 和 Email notification 三个独立区块。Inputs validation 确认后进入独立的 Create project 阶段，其中依次提供 Local create 和 Upload to HPC。默认通知邮箱来自已检测 Phoenix user，例如 `a1234567@adelaide.edu.au`。
- Notification mode 支持 action required + complete、action only、complete only 和 none。通知在任意阶段可改，影响未来 Pilot/Full/Resume 提交，不追溯修改已经提交的 SLURM job，也不使 scientific inputs/settings 失效。
- 项目管理一级表格显示 project、pipeline/version、sample 数、状态、HPC 状态和更新时间；选中项目详情显示 reference、annotation、关键设置、HPC folder、最近资源、attempt 和 report 状态。
- 项目状态必须使用共享规则和研究者可理解的标签，例如 `Ready to upload`、`Ready to run`、`Running`、`Action required` 和 `Completed`；不能把尚未运行的项目笼统显示为 `Ready`。
- 从 Recent/All Projects 打开项目时按状态进入工作目标：未上传进入 Setup，已上传进入 Run，Running/Failed/Stopped 进入 Monitor workspace，Completed 进入 Results/Report。
- Prerequisites 固定为三个一级区块：SSH connection、HPC environment、Pipeline environment。不同 pipeline 使用同级子导航，一次只展开一个固定版本 bundle。
- Setup 上传完成和 Run 阻塞位置可以显示简洁的 `Go to Prerequisites` 链接；它们不是另一套 Prepare 控件，也不替代全局 Environment band。
- 每个完成当前动作的 workflow 页面会把下一可用的操作轻量滚动到视区；这只引导下一步，不自动执行或跳转用户流程。

## Accepted Decisions

- Check project 和 Pilot run 都是可选检查，不阻塞 Full run。
- Pilot run 保留在 Run 页面并明确标记 `Optional`；用户可直接 Full run，已知 OOM/walltime 仍由 Full run 的有限自动资源修复处理。
- 跳过可选检查时只显示简洁状态，不通过重复说明或确认弹窗阻碍用户。
- App 使用 nf-core 原生 `configs/params.yaml`；guide 的 `configure.yaml` 能力由项目 manifest、typed state 和可 review 的生成文件承接。
- 项目创建、HPC 上传和运行是三个不同阶段；即使 UI 连续引导，也不能在状态模型中混为一个动作。
- Local create、Upload to `/hpcfs` 和 Run 是三个不同阶段。
- 旧 guide 是运行能力基线，App 可以简化用户操作，但不能无记录地移除诊断、资源建议或恢复能力。

## Open Decisions

- 暂无会阻塞当前实现的产品决定。
