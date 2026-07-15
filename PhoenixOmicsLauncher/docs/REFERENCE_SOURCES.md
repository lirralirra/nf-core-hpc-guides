# Ginger Island Reference Sources

本文件定义 App 的科学与运行依据。不能只根据当前 UI、单次对话或通用设计建议修改 pipeline 行为。

## 证据优先级

发生冲突时按问题类型判断，而不是简单让某一个来源覆盖全部：

1. **用户最新明确决定**：产品流程、UI 和操作边界。
2. **固定版本 nf-core 官方文档**：参数是否合法、samplesheet schema、pipeline 行为和输出定义。
3. **真实成功项目**：Phoenix 上实际可工作的模块、路径、资源、hotfix、resume 和故障证据。
4. **明确标记为完成的 guide**：面向研究人员的 staged workflow、诊断、报告和自动修复设计。目录存在不代表 guide 已完成。
5. **当前 App 实现**：只能作为现状，不能反过来证明需求正确。

升级 pipeline 版本时必须重新核对官方 Usage、Parameters、Output 和 release notes；不能把旧项目的 workaround 无条件复制到新版本。

## Phoenix 与离线运行参考

### A. University of Adelaide Phoenix introduction

本地保存副本：

[`Introduction_to_Phoenix.pdf`](references/Introduction_to_Phoenix.pdf)

- 来源文件：University of Adelaide, *Introduction to Phoenix*，2023-10-11，31 页。
- 用途：Phoenix 账号、登录、Slurm 与存储的基础运行背景。
- 边界：用于解释学校集群环境，不替代 App 已确认的 `/hpcfs` 路径规则、固定 module 版本或项目特定资源配置。

### B. nf-core offline pipeline download

- 官方文档：https://nf-co.re/docs/nf-core-tools/cli/pipelines/download
- 用途：当登录节点也无法联网或需要向隔离环境交付依赖时，使用 `nf-core pipelines download` 获取固定 pipeline code、institutional configs 和可选 Apptainer/Singularity images。
- App 含义：这是当前 `Prepare pipeline` 的主要下载方式；workflow/config 按 pipeline/version 固定保存，Apptainer images 存入用户共享 cache。App 还从固定 workflow 记录并核验 required-image manifest，计算节点不直接联网下载依赖。
- nf-core/tools 4.x 的未压缩输出可能把 workflow 放在版本命名子目录（例如 `3_26_0/`），而不是旧文档示例中的 `workflow/`。App 必须检测包含 `main.nf` 的实际目录，将路径记录到 bundle 的 `workflow.path`，并让 Prepare、Verify、Pilot、Full 与 Resume 全部读取它；不得重排 nf-core 输出或把示例目录名硬编码为下载成功条件。

## RNA-seq 参考三部分

### A. 真实完成项目

路径：

`/Volumes/DevSSD/rnaseq_projects/oat_oil_gene_analysis_052026/1_oat_rnaseq_nfcore_hpc_pipeline`

关键成功运行：

`1.run_reproducibility_nfcore_final_all30_20260610`

已确认事实：

- nf-core/rnaseq `3.26.0`，Nextflow `25.10.2`，Apptainer `1.2.5`。
- 30 个 oat RNA-seq samples；最终 run 于 2026-06-10 成功。
- 最终统计：435 succeeded，538 cached，约 11h55m。
- 使用 STAR + Salmon、预建 STAR/Salmon indexes、GFF annotation、CSI BAM index 和 `-resume <UUID>`。
- 真实 Phoenix 配置包含大基因组资源、SALMON/STAR 限流、Apptainer PATH 修复、queue/QoS 调整和多份可叠加 hotfix config。
- Phoenix 计算节点的 Nextflow driver 与 task 必须使用已缓存依赖离线运行；固定 pipeline/plugin 的首次下载只在登录节点进行。这是 App 的运行边界，不得因新增验证或自动修复流程而绕开。
- 运行记录中出现的 `/scratchdata1` 已被用户确认为错误且多余的镜像路径。这是反例，不得传播到 App 或 guide；产品路径统一使用 `/hpcfs/users/{ID}/...`。
- 该项目用于证明“什么在 Phoenix 和 oat 大基因组上实际成功”，不是通用默认值模板。

重点文件：

- `README_CURRENT_RUN.txt`
- `scripts/run_nfcore_final_all30_standard.sh`
- `configs/nextflow_hpc.config`
- `configs/hotfix_qos_memory.config`
- `configs/hotfix_star_130.config`
- `configs/hotfix_apptainer_path.config`
- `configs/final_standard_no_skips.config`
- `logs/nfcore_final_all30_11514715.log`
- `logs/nfcore_final_trace_11514715.txt`

### B. 完成 guide

路径：

`/Volumes/DevSSD/projects/rna-seq_guide_agent/nf-core-rnaseq-hpc-guide`

它是 researcher workflow 和执行能力参考，重点包括：

- input validation、samplesheet、project configuration 和 upload。
- preflight preview、environment test、one-sample run。
- `ALLOW_FIXES` 安全修复边界。
- trace-based STAR resource recommendation。
- OOM、walltime、workdir/cache 问题识别与 `-resume`。
- task-level monitoring、reports 和结果下载。

### C. nf-core 官方文档

固定版本 `3.26.0`：

- Usage: https://nf-co.re/rnaseq/3.26.0/docs/usage/
- Parameters: https://nf-co.re/rnaseq/3.26.0/parameters/
- Output: https://nf-co.re/rnaseq/3.26.0/docs/output/
- Repository: https://github.com/nf-core/rnaseq

官方文档用于确认：pipeline parameters 应通过 CLI 或 `-params-file` 提供；`-c` 用于资源和基础设施配置；samplesheet、reference/annotation、resume 和输出规则必须与固定版本一致。

## CUT&RUN / CUT&Tag 参考

### A. 真实完成项目

路径：

`/Volumes/TuckerLab1/2025-MADS31 CUT&Tag/happycuttag_barley_lishi_202606/B`

已确认事实：

- 实验为 barley CUT&Tag，使用 nf-core/cutandrun `3.2.2`。
- 4 个 samples，包含 GFPB replicates、PCB 和 NCB IgG control。
- 使用 MorexV3 FASTA/GTF、CPM、SEACR + MACS2；项目目录包含 E. coli spike-in FASTA，但该完成 run 的 normalisation 是 CPM，不能据此把 spike-in 设为 App 默认或必填项。
- Nextflow `25.04.3`；pipeline report 记录 2026-06-28 成功完成。
- 真实配置证明 barley 需要 CSI indexes、Bowtie2 大基因组资源限制，以及对 `FRAG_LEN_HIST` 等版本特定问题的处理。
- Pipeline report 中的 `/scratchdata1` launch path 是已确认的错误路径用法，不得转换成 App setting、default、bind mount 或建议。
- 项目还包含 negative-control audit、fragment-length、peak calling 和 corrected downstream analyses；这些不应被误当成所有 CUT&RUN 项目的默认步骤。
- nf-core/cutandrun 3.2.2 默认只 deduplicate controls。完成项目的 high-duplication correction 对 treatment 与 NCB control 一致 deduplicate；这支持 App 把 `dedup_target_reads` 作为明确可选项，而不是全局默认。
- MorexV3 FASTA total length used by the corrected MACS2 analysis is `4,225,577,519`; App derives this `macs_gsize` from the selected reference FASTA for each custom genome instead of hardcoding barley data.

重点文件：

- `configs/configure.yaml`
- `nextflow.config`
- `input/samplesheet.csv`
- `PROJECT_INFO.md`
- `results/pipeline_info/pipeline_report.txt`
- `results/pipeline_info/software_versions.yml`
- `results/scripts/run.sh`
- `qc_negative_control_bam_audit/`
- `corrected_dedup_macs2_analysis/`

### B. nf-core 官方文档

固定版本 `3.2.2`：

- Usage: https://nf-co.re/cutandrun/3.2.2/docs/usage/
- Parameters: https://nf-co.re/cutandrun/3.2.2/parameters/
- Output: https://nf-co.re/cutandrun/3.2.2/docs/output/
- Repository: https://github.com/nf-core/cutandrun

官方文档用于确认 samplesheet 的 `group,replicate,fastq_1,fastq_2,control` 结构、control assignment、spike-in 与 normalisation、peakcaller、`-params-file`、resource config 和 `-resume` 行为。

### 当前没有完成 guide

`/Volumes/DevSSD/projects/rna-seq_guide_agent/nf-core-cutandrun-hpc-guide` 目录不能视为完成 guide，也不能作为已验证功能基线。CUT&RUN/CUT&Tag 当前确认的重要依据只有上述真实完成项目和固定版本官方文档；将来 guide 完成后再由用户明确加入参考集合。

## 使用规则

- RNA-seq 功能必须核对真实项目、完成 guide 和固定版本官方文档三部分。
- CUT&RUN/CUT&Tag 功能当前核对真实完成项目和固定版本官方文档，不得假设已有完成 guide。
- 官方文档支持但真实项目未使用的能力，不得宣称已在 Phoenix 验证。
- 真实项目使用但官方版本已移除或改变的参数，不得直接加入新版本。
- 真实项目的 hotfix 应转化为可检测、带版本条件、可记录的 repair recipe，而不是永久硬编码。
- App 的 demo 和测试数据只用于回归测试，不能替代真实成功项目作为运行证据。
