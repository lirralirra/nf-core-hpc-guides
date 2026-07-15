# Product Regression Checklist

每次相关修改至少检查受影响章节。能够自动化的条目应逐步转为 domain、Rust 或 Playwright 测试。

## Connection And Creation

- [ ] SSH 未连接时仍能完成 Setup（含 pipeline settings confirmation）、Inputs 和 Local create。
- [ ] Local create 生成完整 project，不标记为 draft。
- [ ] SSH 未连接时 Upload、Run 和 remote sync 明确不可用。
- [ ] SSH 断开时已有 Local project 可查看和修改。
- [ ] Upload 或 remote sync 失败不删除、不覆盖 Local project。

## Destination State

- [ ] 检测到的 Phoenix user ID 出现在建议 HPC 路径中。
- [ ] HPC parent folder 可编辑。
- [ ] 修改 user、parent folder 或 run folder name 后 confirmation 立即失效。
- [ ] 再确认后展示 confirmed 状态。
- [ ] run folder refresh/reset 操作有效。
- [ ] 用户可见的 HPC project/run folder 使用检测到 ID 的 `/hpcfs/users/{ID}/...` 路径。
- [ ] UI、生成文件、scripts、configs 和 bind options 均不包含 `/scratchdata1`。
- [ ] Active run、work 和完整 results 使用项目 run folder；共享 runtime/image cache 使用 `/hpcfs/users/{ID}/GingerIsland/environment/cache`。
- [ ] 当前 App 不读取、写入或半接入 `p2share`。

## Inputs

- [ ] Scan 显示 sample、pair 和 FASTQ file counts。
- [ ] sample 列表默认只显示少量项目并可展开全部。
- [ ] duplicate sample IDs 和不完整 pairs 阻塞确认。
- [ ] Validate 前不生成 samplesheet。
- [ ] Validate 后 samplesheet 与 scan 的样本及文件一致。
- [ ] reference/annotation 改变后 validation 与 confirmation 失效。
- [ ] no spike-in 不要求 spike-in FASTA。
- [ ] CUT&RUN defaults to CPM and does not link or write a spike-in FASTA unless Spike-in normalisation is selected.
- [ ] CUT&RUN controls-only duplicate handling does not write `dedup_target_reads`; targets + controls writes `dedup_target_reads: true` into params YAML.
- [ ] Generated CUT&RUN config uses CSI for `TABIX_BGZIPTABIX` and `SAMTOOLS_INDEX`, so chromosomes above the TBI 512 Mb coordinate limit do not fail genome preparation.
- [ ] Generated custom-genome CUT&RUN params set `skip_heatmaps: true` and `dt_calc_all_matrix: false`; core alignment, peak and MultiQC outputs remain enabled when nf-core's optional deepTools matrix lacks a BigWig channel.
- [ ] MACS2 computes `macs_gsize` from the validated uncompressed reference FASTA; the UI labels it MACS2 genome size rather than asking for an unexplained effective genome size.

## Pipeline And Project Files

- [ ] Pipeline settings 始终可见。
- [ ] Pipeline settings appear directly beneath Choose analysis, with no duplicate Configure pipeline page in the workflow rail.
- [ ] Pipeline settings must be confirmed before progressing from Project setup to Inputs validation.
- [ ] Create project & upload to HPC is the third workflow stage, available only after the complete Inputs validation confirmation.
- [ ] 修改 pipeline setting 后 confirmation 失效。
- [ ] Local project 包含 params YAML、Nextflow config、run/submit scripts 和 manifest。
- [ ] Run files 可以 review 所有关键配置和脚本。
- [ ] 科学输入变化使确认失效、记录 change history，并创建新的 run attempt，不创建 frozen/revised project。
- [ ] BAM、work、containers 和 pipeline runtime 不作为普通 remote-to-Local sync 内容。
- [ ] Rust 执行层拒绝未知 pipeline 与 `latest`/非数字版本；不同显式数字版本保持独立 bundle，UI 当前只提供 3.26.0/3.2.2。
- [ ] Import project folder 只接受版本受支持且结构有效的 `ginger-island.json`。

## Run

- [ ] Run 页面没有 Pipeline verification；Full run 是主要动作，Check project/Pilot 明确为 optional。
- [ ] 未运行可选检查不会阻塞 Full run，也不会触发重复确认弹窗。
- [ ] Running 时显示 Stop。
- [ ] Failed/Stopped 且可恢复时显示 Resume 或 Restart。
- [ ] 运行中不能编辑正在执行的脚本。
- [ ] 失败后可以 review/edit runtime files，并记录新的 attempt。
- [ ] Prerequisites 只显示一个当前用户的 HPC environment，明确列出 Nextflow、Apptainer、nf-core tools 及检测版本；RNA-seq 3.26.0 与 CUT&RUN 3.2.2 位于独立的 Pipeline environment 子导航。
- [ ] Environment key 包含 Phoenix user、pipeline 和固定版本。
- [ ] 成功 preparation 按 user/pipeline/version 复用；后续项目和 Run 不自动重复准备。
- [ ] 新 pipeline version 显示为独立未准备 bundle，且只有用户在 Prerequisites 明确选择后才 Prepare pipeline。
- [ ] 不同 pipeline/version bundle 路径隔离，共享 image cache；准备新版本不会覆盖旧版本。
- [ ] `Prepare pipeline` 依次显示 Preparing/Pipeline ready，不提交 generic nf-core test profile。
- [ ] Prepare 使用 `-preview` 解析 plugin，但不启动 pipeline task。
- [ ] Prepare 通过官方 `nf-core pipelines download` 创建固定 workflow/config/image cache，不限制不同 container image 数量。
- [ ] 每个 bundle 生成 required-image manifest；只有清单中的每张 image 存在且通过 Apptainer 检查时才显示 Pipeline ready。旧 bundle 缺少该清单必须返回 Prepare pipeline。
- [ ] Required-image manifest has a discovery schema marker. A changed schema re-prepares legacy bundles; it discovers both explicit registry images and quoted bare nf-core image names such as `nf-core/ubuntu:20.04` and maps the latter to Phoenix's `quay.io` registry.
- [ ] Prepare 不自动删除或猜测性修复 cache；缺少 bundle/image cache 时明确要求重新 Prepare。
- [ ] 每个 SLURM Nextflow invocation（Pilot、Full、Resume、Restart）都设置 `NXF_OFFLINE=true` 并传入 `-offline`。
- [ ] `submit.sbatch`、`run.sh` 和 `scripts/pilot_run.sh` 都以 `SLURM_SUBMIT_DIR` 进入项目根目录；在 batch 节点上不依赖 `$0` 推断路径。
- [ ] Prepare pipeline 的固定 pipeline/plugin 下载只在登录节点发生；计算节点不会尝试访问远端 nf-core config 或 plugin registry。
- [ ] Check project 只检测；文件修复必须点击确认。
- [ ] Pilot 保存 sample、有效配置、pipeline/version、结果、trace/resource summary 和应用变化。
- [ ] Pilot project history 不重复复制全部 console output，原始日志仍可按对应 HPC run 查看。
- [ ] repair engine 不改变 biological settings。
- [ ] OOM/walltime 仅对已知退出码重试失败 task；memory/time 随 attempt 增加并受 350 GB/168 h 上限限制，最多 10 次。
- [ ] Generated SLURM executor `exitReadTimeout` is at least the App maximum permitted task walltime (168 h), so a valid long task is never misclassified as an external termination after one hour.
- [ ] PATH/cache/workdir/script 等文件修复必须点击确认后 Resume。
- [ ] `maxRetries=10` 是上限，达到资源上限、quota、inputs 或未知错误时停止。
- [ ] 每个 process 的 `maxForks` 使用 350 GB/CPU 预算并封顶 10。
- [ ] 生成的 Nextflow config 不硬编码全局 `queueSize` 或 `submitRateLimit`。
- [ ] 未知错误停止且不进行猜测性修改或无限重试。
- [ ] Quota/space 错误不会触发自动删除，也不会被标记为自动修复成功。
- [ ] Quota 数值按当前 SSH 用户检测，不把 3T 应用于所有用户。
- [ ] 自动修改/删除命令只能作用于当前确认的 remote run folder。
- [ ] `..`、绝对路径跳转和 symlink 越界会被拒绝。
- [ ] 自动操作不会触碰用户 Home、其他项目、共享目录或全局配置。
- [ ] inputs、reference、annotation、results 和可 Resume 的 `work/` 不会被当作普通临时文件自动删除。

## UI

- [ ] 页面没有重复标签、无意义说明段落或过小文字。
- [ ] 长按钮、步骤名和路径不会被截断或产生不必要换行。
- [ ] 可操作、进行中、已完成和禁用状态视觉上可区分。
- [ ] 主要按钮不过度铺满；前后步骤按钮位置稳定。
- [ ] desktop 与窄窗口中无重叠、溢出或布局跳动。
- [ ] desktop 顶部 title band、工具栏和内容区在小窗口高度下不互相遮挡。
- [ ] 长页面滚动时 desktop ProjectFlowRail 保持可操作；窄窗口保留横向步骤栏。
- [ ] Run job 提交后停留在 Overview，并提供显式 Open monitor 入口，不自动跳进日志。
- [ ] Check project 使用中性检查图标；Full run 的视觉权重高于 Check 和 Pilot。
- [ ] 可执行 action button 的动态反馈在 reduced-motion 下静止，完成和禁用状态不伪装为待点击操作。
- [ ] Environment 未 Ready 时除 Recent projects 首页外只出现同一个浅色全局 band，文案含 `Go to Prerequisites`，整条点击进入 Prerequisites。
- [ ] Environment 未 Ready 不阻塞 Local create，但 Pilot/Full run 必须阻止提交且不会暗中触发 Prepare。
- [ ] Prerequisites 未准备或 verification 失败的 pipeline 只突出 Prepare & verify pipeline；Pipeline ready 后不显示第二个 Verify action。
- [ ] Prerequisites 明确显示 SSH、HPC environment、Pipeline environment 三个一级编号区块；pipeline 子导航一次只展开一个 bundle。
- [ ] 正在下载时显示真实当前组件；旧字面量 `\\t` 状态文件、失败进程和陈旧 PID 都不会永久伪装为 Runtime checking。
- [ ] Brand 进入 Recent projects 首页；顶部 All Projects 进入管理页，两个入口职责不混合。
- [ ] 冷启动 App 始终进入 Recent projects；显式 New/Open project 才进入 Project setup。
- [ ] Environment band 在 Recent projects 与 Prerequisites 不显示，在其他页面居中、整条可点击。
- [ ] Project setup 的 Choose analysis、Project info 和 Email notification 三段有清楚独立边界；Project info 使用 `Confirm project info`，不重复显示 destination 说明。
- [ ] SSH 检测 `a1234567` 后，新项目默认邮箱为 `a1234567@adelaide.edu.au`，已有自定义邮箱不被覆盖。
- [ ] 四种 Notification mode 正确映射到 SLURM END/FAIL；修改只影响未来 Pilot/Full/Resume，不使 scientific confirmation 失效。
- [ ] All Projects 支持搜索和 pipeline/status 筛选；表格展示 pipeline/version、samples、状态、HPC 和更新时间。
- [ ] 选中项目详情展示 reference、annotation、关键 pipeline 设置、HPC folder、最近资源、attempt 与 report 状态。
- [ ] Import project folder 只在 All Projects 出现，并拒绝没有有效 Ginger Island manifest 的普通 folder。
- [ ] Inputs validation 的 reads、reference、annotation 三部分有明确编号和独立视觉层级。
- [ ] Reference 和 Annotation 在实际验证前保持中性；`Validate files & generate samplesheet` 后才显示有效/错误状态，samplesheet 使用 `Verify samplesheet` 确认。
- [ ] Sequencing reads 的 sample metrics 与默认可见 sample IDs 在同一行；展开/收起控制位于 sample list 末尾。
- [ ] 项目状态显示 Ready to upload/Ready to run/Running/Action required/Completed，不使用含义不清的 Ready。
- [ ] 点击 Completed 项目进入 Results；Ready to run、Running、Failed、Stopped 进入 Run workspace；未上传项目进入 Setup。
- [ ] Run 的一级导航清楚区分 Run plan、Monitor、Files，Check/Pilot/Full 与其他 workflow 页使用一致的编号区块层级。
- [ ] Run plan 在 desktop 将 Optional Check project 与 Optional Pilot run 并排；Check 期间显示简短的当前检查内容，Full run 保持唯一主操作。
- [ ] 一级区块使用有色标题带与白色内容区；不存在彩色左边条、整块背景染色或卡片嵌套造成的重复边框。
- [ ] 页面正文不依赖大面积粗体；页面标题、普通区块标题、状态和关键数值的字重层级清楚。
- [ ] 青色、绿色、琥珀和珊瑚红分别稳定表达主操作、成功、待处理和失败，不在普通信息中混用状态色。
- [ ] SSH 成功后原测试按钮变为绿色 Connected，账号与 HPC parent 只显示一次；切换 alias 后立即恢复 Test SSH & detect account。
- [ ] Inputs 只显示一个 Input folder 标题和信息提示，不重复显示 Input files / Folder。
- [ ] ProjectFlowRail 五个阶段始终可点击查看；流程未完成只限制执行动作，不限制导航。
- [ ] 未运行项目进入 Results 时仍能看到 Pipeline results、Local download 和 Project report 结构，下载与生成按钮正确禁用。
- [ ] UI 清楚区分 nf-core MultiQC/pipeline outputs 与下载后本地生成的 Project report。
- [ ] Results 的预期输出按 pipeline 与 save BAM 设置生成；未请求 BAM 时不显示 BAM/CSI 为预期交付物。
- [ ] Results 检查远端每个下载组的实际文件数和大小；默认选中 reports/metadata、tables 和可用 peak calls，coverage tracks 与 alignment files 默认不选且只在用户勾选后传输。
- [ ] Result transfer 只接受固定的白名单下载组，不能通过 UI 或 command 传入任意 remote include pattern。
- [ ] Default CUT&RUN table download includes lightweight `.flagstat` files; the generated Project report labels target deduplication and reports only consistently defined deduplicated fragments when target dedup outputs exist.
- [ ] 环境按 Check environment/Checking environment/Environment ready，bundle 按 Prepare pipeline/Preparing pipeline/Pipeline ready 显示。
- [ ] HPC environment 不显示 image preparation；只有 Nextflow、Apptainer、nf-core tools 全部通过才显示 Environment ready。
- [ ] Check environment 点击后先显示 Checking environment，再显示三个 runtime command 的 Ready/Action required，不组合不同 pipeline 的状态。
- [ ] Prepare coordinator 被中断或 PID 陈旧时不会永久停在 Preparing；重新 Prepare 保留并复用共享 image cache。
- [ ] nf-core/tools 输出使用实际包含 `main.nf` 的版本目录；Prepare 写入 `workflow.path`，inspection、Pilot、Full 与 Resume 不硬编码 `offline_bundle/workflow`。
- [ ] 状态和按钮不使用 Needs attention 或 Retry；需要人工介入时显示 Action required，重新执行仍使用原始动作名称。
- [ ] 自动准备、验证和恢复过程中只显示一行当前活动，不把 command failed 或 usage dump 作为主界面红字。
- [ ] 完整技术错误位于可展开 Technical details 中；Prerequisites 不虚假声称已发送邮件。
- [ ] Pipeline Details 可查看和刷新 preparation log；路径固定在当前 user/pipeline/version bundle 内，不能读取任意 HPC 文件。
- [ ] RNA-seq 3.26.0 的 Prepare/Pilot/Full scripts 使用 `Nextflow/25.10.2`；CUT&RUN 3.2.2 全部使用 `Nextflow/25.04.3`。
- [ ] Check environment 同时检查上述两个固定 Nextflow modules；新 bundle 完成 preparation 后可提交 Pilot/Full。
- [ ] Preparation failure 先给用户可理解的诊断与下一步；可复制已脱敏的紧凑 support report，未知错误不建议猜测性修复。
- [ ] Phoenix read/status polling 不并行建立多个 SSH session；reset/timeout 自动有限重试且不覆盖最后确认状态。
- [ ] 自动 status refresh 中断只显示紧凑 reconnecting 状态，SSH 原文位于 Technical details；恢复后提示自动消失。
- [ ] Submit、Stop、Upload 和远程写文件绝不因 transport error 自动重放。
