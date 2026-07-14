# Ginger Island Workflow States

状态必须由共享 domain rules 决定，不能由单个页面自行猜测。

## 主状态

| State | 含义 | 允许的主要动作 |
| --- | --- | --- |
| Draft | 项目资料尚未完成 | 编辑 Setup，连接或跳过 SSH |
| Inputs ready | 输入已扫描、验证并确认 | Configure pipeline；修改输入会退回待验证 |
| Configured | Pipeline settings 与 destination 已确认 | 创建 Local project |
| Local created | 完整 Local project 文件已生成 | 查看 Run files；连接 SSH；Upload to HPC |
| HPC ready | Project 已同步到 `/hpcfs` 并可远程访问 | Check project、Pilot、Full run |
| Running | 一个远程 attempt 正在运行 | 查看日志、Stop；禁止并行启动冲突任务 |
| Stopped/Failed | attempt 未完成 | 诊断、有限修复、编辑运行文件、Resume 或 Restart |
| Completed | Full run 完成 | 查看结果；同步轻量 project record；开始新的 attempt |

## 阶段边界

### Create project

- 不需要 SSH。
- 在用户选择的 Local parent folder 生成完整 project 和运行文件，不是 draft。
- SSH 未验证时显示提醒，但不得阻塞 Create project。

### Upload to HPC

- 需要已验证 SSH。
- 将确认的 Local project 同步到 `/hpcfs/users/{ID}/GingerIsland/projects/{project}`。
- 建立 work、logs 和完整 output 路径。
- Upload 失败不能删除或破坏 Local project，连接恢复后允许重试。

### Run

- 需要 SSH 和可访问的 HPC project directory。
- Environment 是按用户、pipeline、固定版本复用的执行条件：未 Ready 时仍可进入 Setup、Inputs、Configure、Create、Upload 和 Run 页面；只有远程 job 不能实际执行。
- Check project 与 Pilot run 均可选。
- 用户可以直接启动 Full run；未运行的检查显示 `Not run` 或 `Skipped`，但不阻塞。
- Full run 可直接启动，但界面应保留可选检查状态。

### Reusable HPC environment

- UI 只有一个当前 Phoenix user 的 `HPC environment`；它原子检查所有受支持 pipeline 所需的固定 Nextflow modules、Apptainer 与 nf-core tools，并展示检测到的版本。
- 共享环境使用 `Check environment -> Checking environment -> Environment ready/Action required`；container images 不属于该状态，而属于按 pipeline/version 隔离的 bundle preparation。
- 每个 bundle 使用 `Prepare & verify pipeline -> Preparing pipeline -> Verifying pipeline -> Pipeline ready/Action required`，不同版本互不覆盖，也不自动升级。
- Prepare coordinator 被中断或 PID 陈旧时必须结束 `Preparing` 状态并显示可查看的 preparation log；再次 Prepare 复用共享 image cache，不删除已完成的 cache 文件。
- Verify coordinator 状态必须与真实 `squeue`/`sacct` job 状态核对；coordinator 或 job 已结束时不得永久显示 Verifying。
- 准备完成后自动提交 verification；只有 verification 成功才显示 `Pipeline ready`。旧版本 App 已经准备好的 legacy bundle 不因新增字段而失效。
- Verify 使用 nf-core test profile，不使用 project sample，也不创建 project attempt。
- Verification、Pilot、Full、Resume 和 Restart 提交到 SLURM 后一律以 `NXF_OFFLINE=true` 和 `-offline` 运行；Prepare pipeline 只在登录节点使用官方 `nf-core pipelines download` 创建固定版本的 workflow/config/image cache。
- Verification 从不下载或自动修复依赖；发现缺少 workflow 或 image cache 时进入 Action required，并要求重新执行 Prepare & verify pipeline。
- 未知、quota/space 和权限错误直接进入 Action required。
- Environment 未 Ready 或未 Verified 均不阻塞 Local create 或 Upload；只有 Ready 是提交 project remote job 的必要条件。
- Pilot 保留为 Optional；未运行 Pilot 不阻塞 Full run。

## Confirmation Invalidation Matrix

| 发生变化 | 必须失效的状态 |
| --- | --- |
| Analysis/pipeline | input scan、input confirmation、pipeline confirmation、generated project |
| FASTQ/input folder | scan、samplesheet、file validation、input confirmation |
| Reference or annotation | file validation、input confirmation |
| Samplesheet row/name/pairing | input confirmation |
| Spike-in mode/file | CUT&RUN pipeline confirmation；no spike-in 不要求文件 |
| Pipeline setting | pipeline confirmation |
| SSH user ID/alias | connection-dependent destination confirmation |
| HPC parent folder | destination confirmation |
| HPC run folder name | destination confirmation |
| Project name affecting paths | Local/HPC path review and relevant confirmations |

失效必须立即反映在按钮和状态文字上。旧的 `Confirmed` 不得在依赖值改变后继续显示。

## Project Versus Attempt

- **Project**：可继续修改的科学分析记录；输入或设置变化会失效相关 confirmation 并写入 change history。
- **Attempt**：同一 project 的一次 Environment、Pilot、Full、Resume 或 Restart 执行。
- 内存、walltime、workdir、cache 和安全脚本修复属于 attempt override，并保留变更记录。
- Resume 复用 Nextflow work/cache；Restart 或科学配置变化创建新的 attempt，但仍属于同一个 project。
- Pipeline preparation 是按用户/pipeline/version 保存的全局状态，不是 project attempt；Pilot、Full、Resume、Restart 保留正式 attempt record。
- Pilot record 包括 sample、有效配置、trace/resource summary、结果和应用到 Full run 的变化。
