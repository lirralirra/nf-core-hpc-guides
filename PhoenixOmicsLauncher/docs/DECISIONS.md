# Ginger Island Decision Log

只记录已经确认、会影响后续实现的产品决定。最新明确决定覆盖旧决定，但必须保留变更原因。

## 2026-07-13

### D-001 - 用户要求优先于通用设计建议

- **Status:** Accepted
- 页面保持简洁、研究工作导向。
- 解释文字放入 `i`，正常页面只保留标签、结果、错误、状态和动作。

### D-002 - SSH 与项目创建

- **Status:** Accepted, corrected
- SSH 不是 Setup、input validation、configuration 或 Local create 的前置条件。
- Project 首先完整创建在 Local，不是 draft；SSH 未验证时显示提醒但不阻塞 Create project。
- Upload、Run 和 remote sync 需要 SSH。SSH 断开时已有 Local project 仍可查看和修改。

### D-003 - Local create、HPC upload 与 Run 分工

- **Status:** Accepted
- Local 保存完整 project 文件；`/hpcfs` 保存上传后的 project、active run、完整 results、work、runtime 和 container cache。
- Create、Upload 和 Run 是三个不同状态；Upload 失败可重试，不重新生成或丢失 Local project。
- 运行产生的最终有效配置和轻量结果可同步回同一个 Local project。

### D-004 - 输入作为完整集合确认

- **Status:** Accepted
- FASTQ scan、samplesheet、reference 和 annotation 一起 review。
- `Validate files & generate samplesheet` 负责验证并创建 samplesheet。
- sample 列表默认折叠，仅显示少量样本，可展开全部。

### D-005 - Spike-in 遵循用户选择

- **Status:** Accepted
- CUT&RUN 选择 no spike-in 时不要求本地 spike-in FASTA。

### D-040 - CUT&RUN duplication、normalisation 与 MACS2 genome size

- **Status:** Accepted
- CUT&RUN default normalisation is CPM; spike-in is required only when explicitly selected.
- Target reads remain `controls only` by default, matching nf-core/cutandrun 3.2.2. `targets + controls` is an explicit scientific choice that writes `dedup_target_reads: true`.
- The Results Project report labels the retained paired-end quantity `deduplicated fragments`, never generic `unique reads`.
- For custom genomes with MACS2, Ginger Island calculates `macs_gsize` from the validated uncompressed FASTA. This is shown as `MACS2 genome size` and is an assembly-length estimate, not a user-supplied mappability claim.
- Pipeline settings now live directly below Choose analysis in Project setup; the flow rail therefore has Setup, Inputs, Create project, Run, and Results rather than a duplicate Configure page.

### D-006 - Destination confirmation 必须依赖当前值

- **Status:** Accepted
- SSH identity、HPC parent folder 或 run folder name 改变后，旧确认立即失效。
- HPC parent folder 可编辑，默认值使用检测到的 Phoenix user ID。

### D-007 - Run 的主次关系

- **Status:** Accepted
- Full run 是主要操作。
- Check project 和 Pilot run 位于 Full run 上方，均为可选。
- 用户可以直接启动 Full run；跳过检查不弹出重复说明，也不造成阻塞。
- Stop、Resume 在适用状态必须可见。

### D-008 - 运行文件必须可 review

- **Status:** Accepted
- Run files 包括 nf-core params YAML、Nextflow config、run/submit scripts 和 repair overrides。
- 不能只展示某一个 stage wrapper。

### D-009 - 自动修复的边界

- **Status:** Accepted
- 恢复旧 guide 的已知基础设施/资源问题检测、有限修复、记录和 Resume。
- 自动修复不得修改样本、reference、annotation 或生物学设置。

### D-010 - UI 以层级与可操作性为先

- **Status:** Accepted
- 按钮需要明显可点击并在操作后改变状态。
- 主要按钮可以稍大但不整行铺满；前后步骤按钮保持紧凑。
- 减少粗体和过小字体，通过共享设计系统完成全局调整。

### D-011 - 各 pipeline 的参考集合必须明确记录

- **Status:** Accepted
- RNA-seq 的重要参考由真实成功项目、完成 guide、固定版本 nf-core 官方文档组成。
- CUT&RUN/CUT&Tag 当前没有完成 guide，其重要参考是已完成的 barley CUT&Tag 项目和固定版本官方文档。
- 目录存在不能作为 guide 已完成的证据；guide 只有经用户明确确认完成后才能加入参考集合。
- 官方文档决定参数和 schema；真实项目证明 Phoenix 行为；已完成 guide 才能提供已确认的 researcher workflow 与诊断设计。
- 详细路径、版本和链接记录在 `REFERENCE_SOURCES.md`。

### D-012 - Pipeline preparation debug 不进入项目历史

- **Status:** Accepted
- Pipeline preparation 可能产生大量临时诊断和中间修改，这些不记录到 project history，也不批量同步回 Local。
- 全局只保留最终 Ready/Failed 状态；Pilot/Full run 记录实际采用的有效配置变化。

### D-013 - Pilot run 保留正式记录

- **Status:** Accepted
- Pilot 使用真实项目 sample，其配置、结果和资源证据会影响 Full run，因此需要记录。
- Pilot record 包括所选 sample、pipeline/version、有效配置、结果、trace/resource summary 和应用到 Full run 的修改。
- Project history 保存结构化记录和关键变化，不重复保存每一行 console output；原始日志留在对应 HPC run 中供需要时查看。

### D-014 - 已知运行错误自动修复并 Resume

- **Status:** Accepted
- Full run 对明确识别的 OOM、walltime 使用 Nextflow dynamic resources，只重试失败 task 并逐次增加 memory/time；达到资源或 retry 上限后停止。缺少固定 pipeline/image 或 Apptainer module 自动修复并 Resume。
- PATH、cache、workdir、script 等文件修改必须等待用户点击 `Apply fix & resume`。
- 自动修复必须限制次数并保留简洁记录。
- 未知错误立即停止，不进行猜测性脚本修改或无限重试。

### D-015 - Quota 不能自动修复

- **Status:** Accepted
- 当前用户提到的 3T quota 属于 Phoenix 外部分配；App 不能扩大 quota，也不能把移动或删除文件描述为修复 quota。
- App 可以检测当前用户实际 quota/usage、估算空间并提前提醒，但不能把 3T 硬编码为所有用户的限制。
- Quota 不足时不得自动删除 `work/`、results、inputs、indexes 或其他文件；需要用户释放空间、选择其他安全位置或联系 HPC 管理员。
- 空间问题解决前，不自动 Resume。

### D-016 - 只使用当前 HPC project folder 模型

- **Status:** Accepted, corrected
- App 使用 `/hpcfs/users/{检测到的用户ID}/...` 作为用户可见的 HPC project/run folder。
- `/scratchdata1` 是错误且多余的镜像路径，造成混淆；App 和 guide 均不得使用、生成、绑定、展示或建议该路径。
- 真实完成项目中的 `/scratchdata1` 记录是反例，不能被解释为成功存储策略。
- Active run、work、完整 results、cache 和 runtime 均遵循 `/hpcfs/users/{ID}/GingerIsland/...` 模型。

### D-017 - 自动文件操作限制在当前 run folder

- **Status:** Accepted
- 自动修改和删除只能发生在当前项目已确认的 HPC run folder 内。
- 必须验证 canonical/real path，拒绝 path traversal 和 symlink 越界。
- 不碰用户 Home、其他项目、共享目录、全局配置或 shell profile。
- Inputs、reference、annotation、results 和用于 Resume 的 `work/` 不是可随意删除的临时文件；任何清理能力需要单独的安全规则。

### D-018 - p2share 暂不接入

- **Status:** Accepted, deferred
- 当前 App 只实现 Local project 与 `/hpcfs` active project/run。
- `p2share` 不参与 Create、Open、Upload、Run、reference selection 或 result sync。
- 已存在的 share reference/index 保持不变；未来接入必须作为单独设计，不得在当前实现中半接入。

### D-019 - Pipeline preparation 从 Run 页面移到 Prerequisites

- **Status:** Accepted, corrected by D-024
- Run 页面不再提供 Smoke/Environment test；环境验证属于 Prerequisites。
- Prerequisites 按 Phoenix user、pipeline 和固定版本准备可复用环境；当前只显示 RNA-seq 3.26.0 和 CUT&RUN 3.2.2。
- Environment/Pipeline 状态由全局 band 显示，`Prepare pipeline` 只在 Prerequisites；未准备不阻塞 Local create。

### D-020 - Check、Pilot 与 Full run

- **Status:** Accepted
- Run 页面依次展示可选 `Check project`、可选 `Pilot run` 和主要 `Full run`。
- Check 只检测；文件修复必须由用户点击确认。Pilot 默认选择 FASTQ 总大小最大的完整样本，并允许更换。
- OOM/walltime、缺少固定 pipeline/image 和 Apptainer module 可自动修复并 Resume；其他文件修改需要确认；未知、输入和 quota 错误停止。

### D-021 - 资源与 retry

- **Status:** Accepted
- 并发内存预算 350 GB；每个 process 的 `maxForks` 根据 memory/CPU 计算并封顶 10。
- `maxRetries=10` 是上限，不是固定次数。
- 不硬编码 workflow 全局 `queueSize`、`submitRateLimit` 或 100-job 上限，使用 Nextflow/SLURM 正常调度。

### D-022 - Environment 只限制远程执行

- **Status:** Accepted
- Environment Ready 不是项目创建或上传的前置条件。已确认 pipeline settings 后可进入 Inputs；Inputs、Local create 与 Upload 均不依赖 Environment 状态。
- 未 Ready 时，Run 页面仍可打开，但 Pilot/Full run 不提交 job，也不自动开始 Prepare；用户通过全局 band 进入 Prerequisites 主动准备。
- Environment 路径在 Prerequisites 中完整显示并自然换行，不使用省略号隐藏末尾目录。

### D-023 - Pipeline preparation 创建官方离线 bundle

- **Status:** Accepted, corrected
- Prerequisites 显示 Runtime modules、Pinned pipeline、Container images 三项的真实状态；Preparing pipeline 时显示当前检查或下载项，并自动刷新。
- 该动作检查 Nextflow/Apptainer，并在登录节点执行官方 `nf-core pipelines download`，固定版本下载 workflow、configs 与 Apptainer images 到可复用 cache；随后用 `-offline -preview` 检查 bundle。它不启动 nf-core task，也不运行 sample。
- 所有后续 SLURM 运行只使用这个 bundle/cache；真实 project 不按需联网下载镜像。

### D-024 - Verify pipeline 自动验证可复用环境

- **Status:** Superseded by D-037
- 验证仍使用 nf-core test profile 的小型测试数据，不使用 project sample；但不再作为独立用户动作，而是 `Prepare & verify pipeline` 的自动第二阶段。
- Verify 使用 nf-core test profile 的小型测试数据，不使用 project sample；Pilot 才验证真实项目 sample 和资源。
- Verify 只验证已经准备的 bundle/image cache，绝不下载或修复依赖。若 cache 缺失，明确要求重新 Prepare；不同镜像数量不设人为上限。
- 未知错误、quota/space 和权限错误立即停止。不得自动删除 cache，也不把详细 debug 写入 project history。

### D-025 - Phoenix 计算节点始终离线

- **Status:** Accepted
- 自动 verification、Pilot、Full run、Resume 和 Restart 的每个 SLURM Nextflow invocation 必须设置 `NXF_OFFLINE=true` 并使用 `-offline`。
- 固定 pipeline、plugin 和 nf-core config 的首次下载只允许在登录节点的 Prepare pipeline 中进行；计算节点只使用对应 environment cache。
- 如果登录节点也不能联网，App 报告需要预装 cache，不得转而让计算节点联网。

### D-026 - 一个 HPC environment，多版本 bundle

- **Status:** Accepted
- Prerequisites 只展示一个属于当前 Phoenix user 的 `HPC environment`，不再把 RNA-seq 和 CUT&RUN 表现为多个独立 environment。
- Nextflow runtime 与 Apptainer image cache 在 `/hpcfs/users/{ID}/GingerIsland/environment/cache` 共享，减少相同镜像的重复存储。
- Workflow 与 configs 按 `/hpcfs/users/{ID}/GingerIsland/environment/bundles/{pipeline}/{version}` 隔离。项目始终运行确认时的固定版本；准备新版本不覆盖旧版本。
- Pilot run 保留并标记 Optional；可直接 Full run，Full run 对已知 OOM/walltime 继续按有限规则自动扩容并 Resume。

### D-027 - Desktop 导航与 Run 操作层级

- **Status:** Accepted
- Desktop 顶部保留一条轻量有色 title band，使工具栏不贴窗口边缘。
- 长页面的项目流程 rail 在 desktop 保持可见；窄窗口退化为可横向滚动的步骤栏。
- Run 默认停留在 Overview。提交 Check、Pilot 或 Full job 后不自动打开终端；运行时提供明确的 `Open monitor` 入口。
- `Monitor` 包含进度和日志；`Check project` 使用中性检查图标，只有成功结果使用完成状态。
- Check project 与 Pilot run 是 Optional 辅助操作；Full run 是唯一视觉主操作，使用更大、明确的 action surface。
- 真正可执行的 action button 有统一、克制的动态边缘反馈；成功、禁用和普通 toolbar command 不使用该效果。

### D-028 - 全局 Environment 状态与项目中心

- **Status:** Accepted
- Environment 未 Ready 时只使用一个全局状态 band；band 同时显示状态与 `Go to Prerequisites` 目标，整条可点击。Recent projects 与 Prerequisites 不显示该 band。
- Setup、Run 和其他页面不再各自实现 Environment banner 或 pipeline action；`Prepare & verify pipeline` 只在 Prerequisites 出现。
- Prerequisites 中未准备或验证失败的 pipeline row 使用清晰的 warning surface，且只显示 `Prepare & verify pipeline` 主动作；Pipeline ready 后不显示第二个 action。
- Brand 进入 Recent projects 首页；顶部 `All Projects` 进入独立项目管理页，不直接打开普通 folder picker。
- 项目管理页使用可筛选表格和选中项目详情；`Import project folder` 只接受带有效 `ginger-island.json` 的 Ginger Island project。
- 管理页的一级字段是 pipeline/version、samples、workflow 状态、HPC 状态和更新时间；reference/annotation、关键设置、资源、attempts 与 reports 属于二级详情。
- 前端 pipeline 列表读取统一 registry；Rust pipeline catalog 在执行层再次校验受支持 pipeline 与明确的数字固定版本，并拒绝 `latest`。UI 当前仍只提供 3.26.0/3.2.2，不妨碍不同显式版本 bundle 共存。
- 经 deletion test 确认无调用的旧 UI 文件和旧 redirect routes 删除，不保留两套工作流界面。

### D-029 - App 启动、Setup 分组与运行通知

- **Status:** Accepted
- App 启动进入 Recent projects；Project setup 只通过显式 `new` 或 `open` 路由状态进入，不根据 active draft 内容猜测启动目的。
- Environment band 在 Recent projects 与 Prerequisites 隐藏，在其他需要状态的页面居中显示并整条导航到 Prerequisites。
- Project setup 的 Analysis、Project identity/paths 和 Notifications 是三个独立视觉与状态区块。
- 默认邮箱由实际 SSH 检测到的 Phoenix user 生成，格式为 `{userId}@adelaide.edu.au`，不从手工路径推断账号。
- 通知模式是可随时修改的运行偏好。每次 Pilot、Full 或 Resume 使用 `sbatch --mail-type/--mail-user` 覆盖；当前已提交 job 保持原设置。

### D-030 - 项目默认落点与工作区层级

- **Status:** Accepted
- Prerequisites 使用 SSH connection、HPC environment、Pipeline environment 三个编号一级区块；RNA-seq/CUT&RUN 是 Pipeline environment 的子导航，不再同时铺开。
- Environment 组件状态读取真实 TSV；兼容旧脚本写出的字面量 `\\t`，失败或陈旧 PID 不得永久显示 `Checking`。
- 项目列表使用共享状态标签。已上传但未运行显示 `Ready to run`；Completed 默认进入 Results，Running/Failed/Stopped 和 Ready to run 进入 Run workspace，其余进度进入 Setup。
- Run workspace 的一级导航是 `Run plan`、`Monitor`、`Files`。Check、Pilot、Full 使用与 Setup/Inputs 一致的编号区块骨架，Full 保持唯一主要操作。
- Environment 未 Ready 不阻塞 Create/Upload。上传完成区和 Run 阻塞位置提供 `Go to Prerequisites` 链接，但不在这些页面复制 Prepare/Verify 操作。

### D-031 - 全局界面层级与状态色

- **Status:** Accepted
- 一级工作区块统一使用完整边框、有色标题带和白色内容区；不使用整块染色、彩色左边条或卡片嵌套表达层级。
- 普通标题使用中等字重，页面标题和关键数值才允许更高字重；不通过大面积粗体制造重点。
- 青色用于导航与主要操作，绿色只表示已通过/已完成，琥珀用于待处理，珊瑚红用于失败或危险；普通信息使用中性灰蓝。
- SSH 主动作承担连接状态：未连接显示 `Test SSH & detect account`，成功后同一按钮变为绿色 `Connected`；不得再显示重复的 Connected 状态标题。切换 alias 必须立即使连接失效并恢复测试动作。
- Inputs 使用单一 `Input folder` 标题和信息提示，不重复显示 `Input files` 与 `Folder`。Run 的 Full run 是唯一主要运行操作，Monitor 与 Files 保持一级可见入口。

### D-032 - 流程导航可查看，执行动作按状态限制

- **Status:** Accepted
- 左侧 ProjectFlowRail 的 Setup、Inputs、Create project、Run 和 Results 始终可以进入查看；流程状态不禁用导航。
- 未上传时 Run 显示上传前置状态但不能提交；未完成运行时 Results 仍展示 Pipeline results、Local download 与 Project report 的固定结构，未满足条件的动作保持禁用。
- `Pipeline results` 是 Phoenix 上的 nf-core 输出和 MultiQC；`Project report` 是将结果下载到 Local 后由项目 R 脚本生成的简洁摘要，两者不得混为同一个报告。

### D-033 - 异步操作状态语言

- **Status:** Accepted
- 共享环境使用 `Check environment` → `Checking environment` → `Environment ready`；pipeline bundle 使用 `Prepare & verify pipeline` → `Preparing pipeline` → `Verifying pipeline` → `Pipeline ready`。
- 待操作使用青色，进行中使用琥珀色并显示一行当前活动，完成使用绿色；只有流程停止且需要用户介入时使用珊瑚红 `Action required`。
- 不使用 `Needs attention` 或 `Retry ...` 作为按钮/状态。失败后动作仍使用原始动词，例如 `Prepare & verify pipeline`。
- 主界面不得直接显示 `command failed:`、usage dump 或完整命令输出。显示简洁结果，技术信息放在可展开的 `Technical details`。
- HPC environment 只有所有固定 Nextflow modules、Apptainer 与 nf-core tools 都 Ready 才能显示 Ready；pipeline images 由 `Prepare & verify pipeline` 单独管理。
- 当前项目 Run/Pilot/Full 的人工操作通知使用 SLURM 邮件设置；Prerequisites 登录节点准备任务尚无可靠邮件通道，不得在 UI 中声称已发送邮件。

### D-034 - Pipeline preparation log review

- **Status:** Accepted
- Pipeline Details 提供 `View preparation log`，在 App 内读取固定 bundle 下 `logs/prepare.log` 的最新 300 行。
- Preparing 时已打开的 log 自动刷新；用户也可以手动刷新。主界面仍只显示简洁状态，不直接铺开完整命令输出。
- 完整远端路径必须可见；后端只允许读取当前 Phoenix user、受支持 pipeline 与固定 version 推导出的 log path，不接受任意远端路径。
- Log review 先显示已知错误分类与推荐动作，再显示原始日志。未知错误只要求发送诊断报告，不提供猜测性修复。
- `Copy diagnostic report` 包含 pipeline/version、组件状态、固定 log path 与最近 80 行，并清理明显 credential/token；不包含项目 FASTQ、reference、annotation 或完整历史日志。

### D-035 - HPC runtime 与 pipeline images 分离

- **Status:** Accepted
- `HPC environment` 只检查 Nextflow、Apptainer 与 nf-core tools；一级界面显示三项及检测版本，environment root 只显示一次。可执行文件完整路径属于技术详情，不挤入主状态行。
- Container images 不属于 `Check environment`。它们属于选定 pipeline/version 的 `Prepare & verify pipeline`，其完整性由自动 offline verification 验证。
- `Check environment` 是单个 Phoenix user 的原子结果，不得从 RNA-seq/CUT&RUN 两个 bundle 中拼出 Runtime Ready 与 Images Not checked。
- Phoenix 上观察到旧 preparation coordinator PID 已消失、无 `.ready/.failed` marker，log 停在 `nextflow inspect`。因此 preparation 必须捕获 HUP/INT/TERM、将陈旧 PID 归为 Action required、降低 login-node Nextflow JVM 上限，并通过官方共享 cache 复用已下载镜像。
- nf-core/tools 4.0.2 实测将 RNA-seq workflow 写入版本目录 `offline_bundle/3_26_0/`，不是旧示例的 `offline_bundle/workflow/`。App 记录受 bundle root 限制的 `workflow.path`，Prepare、inspection、Verify、Pilot、Full 与 Resume 统一读取该路径，不重排 nf-core 输出目录。
- 该决定替代 D-033 中“Runtime 与 Images 都 Ready 才能显示 Environment ready”的旧表述；Environment ready 现在只代表三项 runtime command 可用，Pipeline ready 才代表固定 workflow/config/images 已准备。

### D-036 - Phoenix 状态查询使用单一可靠通道

- **Status:** Accepted
- 自动状态查询、log tail 和只读文件检查通过同一个串行 SSH read channel；Phoenix 短暂 reset/timeout 时最多重试两次，避免多个页面同时建立连接。
- Submit、Stop、Upload、写文件和其他有副作用命令不进入自动重试，避免重复提交或重复修改。
- 自动轮询失败时保留最后一次确认状态并显示简洁的 `Status refresh interrupted. Reconnecting automatically.`；原始 SSH 文本只放在可展开的 Technical details。
- Prerequisites 的 HPC environment 与 pipeline status 顺序检查；Monitor 的 job、log 和 environment 状态顺序刷新。轮询未完成时不得开始重叠的一轮。

### D-037 - Pipeline-specific Nextflow compatibility and one combined preparation flow

- **Status:** Accepted
- The runtime catalog pins RNA-seq `3.26.0` to `Nextflow/25.10.2` and CUT&RUN `3.2.2` to `Nextflow/25.04.3`. The latter is documented by the completed CUT&Tag project and was rechecked against the locally staged CUT&RUN `3.2.2` workflow; `Nextflow/25.10.2` is not compatible with that workflow's older optional-output syntax.
- `Check environment` validates every fixed Nextflow module required by the supported pipelines, plus Apptainer and nf-core tools. Pipeline Details show the exact module selected for that pipeline; the main page does not list unrelated installed module versions.
- The user-facing action is `Prepare & verify pipeline`. It prepares on the login node, then automatically verifies the fixed offline bundle and cache on SLURM. The visible lifecycle is `Preparing pipeline` -> `Verifying pipeline` -> `Pipeline ready`.
- A verification failure returns to `Action required`; selecting the same action safely re-prepares the current bundle and reuses the shared cache before verifying again. Separate Verify controls and `Pipeline not verified` labels are removed.
- Preparation and verification have distinct, fixed-path logs available from Pipeline Details. Neither log accepts an arbitrary remote path.

### D-038 - Guided workflow hand-offs and selective results downloads

- **Status:** Accepted
- Project setup uses `Choose analysis`, `Project info`, and `Email notification`. The remote destination confirmation is expressed by the Project info action, not by a repeated explanatory destination block.
- FASTQ pairing is reviewed before file validation; reference/annotation remain neutral until their explicit validation. The subsequent confirmation is `Verify samplesheet`, because the FASTQ/reference/annotation checks have already occurred.
- After a successful workflow action, the next available action is scrolled gently into view. This is navigation guidance only: no next action is executed automatically.
- Check project and Pilot run are parallel optional preparation actions. Full run remains the single primary Run action.
- Results downloads are selected by fixed output groups discovered on the remote project. Reports/run metadata, tables, and available peak calls are selected by default. Coverage tracks and BAM/CRAM alignments require explicit selection. The backend accepts only these whitelisted groups and never arbitrary remote patterns.

### D-039 - Reusable pipeline verification records

- **Status:** Accepted
- A successful offline verification is recorded once per Phoenix user, pipeline and pinned version, with the remote verification timestamp.
- Later projects and later runs using that same key reuse the verified bundle without an automatic environment check or a repeated verification step. Prerequisites remains the single place for an explicit manual refresh.
- A version change creates a separate bundle identity. It is not implicitly verified; the user may choose `Prepare & verify pipeline` for that version.

### D-041 - Offline preparation is the reusable readiness boundary

- **Status:** Accepted; supersedes the verification parts of D-024, D-037 and D-039.
- Phoenix must remain offline on compute nodes. nf-core CUT&RUN's generic `test` profile declares GitHub URL inputs, so submitting it as a supposedly offline verification job produces a false failure even when the downloaded bundle and image cache are valid.
- The reusable lifecycle is `Prepare pipeline` -> `Preparing pipeline` -> `Pipeline ready`. Preparation downloads the fixed bundle/config/images on the login node, verifies the confined workflow path and image cache, and runs only `nextflow -offline -preview`; it never starts a generic SLURM test run.
- Real input, container execution and resource validation are project-specific and occur in `Check project` or optional `Pilot run`. A ready bundle is immediately eligible for Pilot/Full run; obsolete verification markers and logs are ignored.

### D-043 - Required-image manifest defines offline pipeline readiness

- **Status:** Accepted
- An arbitrary non-empty shared Apptainer cache is not evidence that a pipeline can run offline. `Prepare pipeline` first uses the official nf-core download flow, then records container declarations from the pinned workflow in a bundle-specific required-image manifest and validates every corresponding cache image on the login node.
- A bundle is `Pipeline ready` only when its workflow, manifest, and every manifest image are present. Legacy bundles without a manifest return to `Prepare pipeline` and are safely re-prepared using the shared cache; the App does not delete shared images.
- This decision follows the observed CUT&RUN failure where `python:3.8.3` was absent from an otherwise non-empty cache and a compute node attempted to reach `quay.io`. It supersedes the generic “any cached image means ready” behavior.

### D-044 - CUT&RUN large-genome indexes use CSI

- The successful barley CUT&Tag project proves that `nf-core/cutandrun` 3.2.2 requires `tabix -C` for its generated annotation BED and `samtools index -c` for large chromosomes that exceed TBI's 512 Mb coordinate limit.
- Ginger Island emits those two process-specific overrides only for CUT&RUN, plus the proven reporting-only `FRAG_LEN_HIST` tolerance. This is a runtime compatibility rule, not a user-selected biological parameter.

### D-042 - Generated Slurm scripts resolve the submit directory

- **Status:** Accepted
- Slurm stages batch scripts in its own spool directory, so generated `submit.sbatch`, `run.sh`, and `scripts/pilot_run.sh` must use `SLURM_SUBMIT_DIR` when available. They retain a `BASH_SOURCE`-based fallback for direct local execution.
- Generated scripts are regression-tested with `bash -n`; template tests must validate syntax, not only look for expected text.
- CUT&RUN pilot clears the control column with a quoted CSV line rewrite before the one-sample run. The full run retains the confirmed control design.

### D-045 - Long Phoenix tasks must not outlive Nextflow status collection

- **Status:** Accepted
- Phoenix may keep a valid SLURM task in `RUNNING` for longer than one hour. A generated `exitReadTimeout = '60 min'` caused Nextflow to label a still-running CUT&RUN Bowtie2 alignment as an unknown external termination.
- Generated configurations set `exitReadTimeout = '168 h'`, matching the App's enforced maximum task walltime. This preserves a real long task until Slurm supplies its terminal state instead of fabricating a failure.
- This is an executor-lifecycle rule. It applies to both supported pipelines and does not change biological settings, resource requests, retry limits, or the user's project files outside the confirmed run folder.

### D-046 - Required-image manifests are versioned and include bare nf-core image names

- **Status:** Accepted
- nf-core modules may declare a container as a bare, version-tagged image name such as `nf-core/ubuntu:20.04`. With Phoenix's configured Apptainer registry this resolves to `docker://quay.io/nf-core/ubuntu:20.04`; it is as required for offline execution as an explicitly prefixed `quay.io/...` image. Matching requires the tag so workflow-relative include paths cannot be mistaken for containers.
- Preparation discovers both explicit registry references and quoted bare image names across the downloaded workflow/config source, normalises them to the Phoenix Apptainer cache names, and validates every image before declaring the bundle ready.
- The manifest schema is versioned. A discovery-rule change deliberately makes old manifests return to `Prepare pipeline`, so an incomplete legacy cache cannot be reused as an offline-ready environment.

### D-047 - CUT&RUN custom-genome projects skip unstable heatmap matrices

- **Status:** Accepted
- Ginger Island CUT&RUN projects always use a confirmed custom FASTA/GTF rather than an iGenomes genome. In nf-core/cutandrun 3.2.2, the optional deepTools gene matrix can receive an empty BigWig channel for this layout and abort an otherwise valid pipeline.
- Generated params set `skip_heatmaps: true` and `dt_calc_all_matrix: false`. Alignment, duplicate handling, peak calling, primary QC and MultiQC remain enabled. This follows the completed barley project and prevents a reporting-only failure from blocking core results.
- This is a runtime/report compatibility default, not a biological setting. Users may revise generated run files after stopping a run if a project deliberately requires those heatmaps.

### D-048 - Create and upload follow complete input validation

- **Status:** Accepted
- Pipeline settings confirmation stays directly below Choose analysis in Project setup. It is required before proceeding to Inputs validation and is invalidated when the selected pipeline, version, or settings change.
- The rail has five stages: Project setup, Inputs validation, Create project, Run, and Results. There is no separate Configure pipeline stage.
- Create project is available only after the complete input set and samplesheet have been verified. Its single stage first creates or updates the Local project, then offers Upload to HPC when SSH and the current destination have been confirmed.
- Local creation remains independent of SSH and reusable environment readiness. Upload still requires the current SSH identity and destination confirmation; Pilot/Full run additionally require the matching pipeline bundle to be ready.
