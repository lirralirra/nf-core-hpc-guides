# Reference Parity

完整证据来源见 `REFERENCE_SOURCES.md`。RNA-seq 必须同时核对真实完成项目、完成 guide 和固定版本 nf-core 官方文档。CUT&RUN/CUT&Tag 当前只有真实完成项目和固定版本官方文档，没有完成 guide。

本表防止 App 在改进 UI 时遗失 guide 已有能力或真实项目已经证明必要的 Phoenix 行为。状态只能在实现并验证后标记为 Complete。

| Capability | Completed guide | Current App | Required direction | Status |
| --- | --- | --- | --- | --- |
| Input scan and samplesheet | Shell scan/validation scripts | Graphical scan, validation and samplesheet | 保留 App 体验并覆盖 guide 校验规则 | Partial |
| Project configuration | Reviewable `configs/configure.yaml` | Typed state + generated native `configs/params.yaml` | 保留 native YAML，并在 Run files 中 review | Partial |
| CUT&RUN duplicate handling | Completed project required a high-duplication correction after the original run | Explicit controls-only / targets + controls setting, generated native parameter, and report summary | Keep nf-core default while making target dedup a reviewable scientific choice | Improved |
| CUT&RUN custom MACS2 genome size | Corrected barley analysis calculated MorexV3 FASTA total length | Derived from the validated selected FASTA | Do not hardcode barley; record the generated `macs_gsize` | Improved |
| Project metadata | `PROJECT_INFO.md` + configure YAML | Project manifest/state | 确保生成文件与 UI snapshot 一致 | Partial |
| Nextflow config | Phoenix SLURM/Apptainer limits and large-genome examples | 基础 Phoenix config | 恢复缺少的 process overrides、retry 和资源规则 | Partial |
| Preflight preview | Real project inputs with `-preview` | Implemented | 保留并显示清晰结果 | Complete |
| Pipeline preparation | Cache warm-up, runtime directory preparation | One user-level HPC environment with shared runtime/images and versioned bundles | `Prepare pipeline` 在登录节点创建固定 bundle/config 并复用共享 image cache，再使用离线 preview 检查 workflow/config；实际执行由 project Check/Pilot 覆盖 | Improved |
| Limited safe fixes | Cache/TMP/work preparation and resume retry | Known resource exits use bounded Nextflow dynamic retry; file fixes remain confirmed | Check 只检测；继续补全可确认的 file repair recipes | Partial |
| Pilot sample selection | First/user/smallest/largest | Smallest/largest logic | 提供清晰默认值并保留可扩展选择 | Partial |
| Pilot trace analysis | Parses trace and recommends STAR resources | Trace generated but not analysed | 自动生成 reviewable attempt override | Missing |
| OOM/time/workdir recovery | Detect, adjust and resume | OOM/walltime task retries increase memory/time within limits; workdir remains manual | 补全 driver-level diagnosis、结构化记录和可确认的 workdir repair | Partial |
| Full run resume | `-resume`, resource limits and STAR override | Manual Resume supported | 使用 attempt overrides 并显示变化 | Partial |
| Monitoring | squeue, disk, Nextflow history, sacct, failure signature, task `.command.err` | Nextflow/SLURM output/error tails | 恢复 task-level diagnosis and resource evidence | Partial |
| Run-file review | Guide exposes script/config sources | Only stage scripts displayed | 显示 params, Nextflow config, run, submit and overrides | Missing |
| HPC identity/destination | Manual configuration | SSH identity detection and destination confirmation | 保留 App 改进；任何路径变化使确认失效 | Improved |
| Local create without SSH | Template can be created locally | Create/upload currently coupled | 先创建完整 Local project；SSH 连接后再上传 `/hpcfs` | Missing |
| Validation gating | Guide要求 preflight before full run | Environment/Pilot optional | 这是有意产品变化，保留 optional | Intentional difference |
| Multi-pipeline support | RNA-seq guide only | RNA-seq and CUT&RUN | 共享能力，pipeline-specific rules 分离 | Improved |
| Proven Phoenix hotfixes | Successful projects record STAR/Salmon, Apptainer PATH, CSI and reporting fixes | CUT&RUN emits its proven CSI and reporting compatibility overrides; remaining recipes stay version/pipeline-specific | Do not apply a completed-project hotfix outside its matching pipeline/version | Improved |
| Evidence provenance | Guide and completed projects retain reports/configs/logs | App does not expose source/evidence for generated decisions | 记录最终有效配置及必要依据，不记录大量 environment verification debug history | Missing |

## Parity Rule

- `Improved` 和 `Intentional difference` 必须有明确产品理由。
- `Missing` 不能因为 UI 看起来完成而改成 `Complete`。
- 迁移 guide 脚本时，应保留安全边界，不直接复制过时的 module/version/path 假设。
- Biological settings 永远不能由 repair engine 自动修改。
- `Complete` 同时要求：符合固定版本官方 schema、通过 App 测试、并且没有破坏真实项目所证明的 Phoenix 条件。
