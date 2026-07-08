# 接力 Prompt（新对话粘贴这一整段）

我在用 Cowork 继续一个已经进行中的项目，请先读下面的现状，再从「当前首要任务」开始做。全程中文回复，设计要美观。

## 项目
给 Tucker Lab（植物方向，Adelaide）做一个 nf-core HPC 分析指南的「合集网站（hub）」。已有两个做好的静态指南网站，要把更多 nf-core pipeline 的指南逐个加进来，用一个蒙德里安（Piet Mondrian）风格的首页作为入口。

## 文件位置（都在我已连接的文件夹里）
- 根/未来仓库：`/Volumes/TyermanLab1/projects/rna-seq_guide_agent/`
  - `index.html` —— 仓库根重定向页（自动跳到 `combined-guide/index.html`，本地预览也稳定）
  - `combined-guide/index.html` —— **蒙德里安风格 hub 首页（当前要美化的就是它）**
  - `combined-guide/ROADMAP.md`、`DEPLOY.md`、`HANDOFF_PROMPT.md`、`OLD_RNASEQ_REPO_index.html`
  - `nf-core-rnaseq-hpc-guide/` —— 已上线指南（紫色主题，含 style.css，已加「← All guides」导航）
  - `nf-core-cutandrun-hpc-guide/` —— 已上线指南（玫粉主题）

## 当前首要任务
所有 roadmap 中的初版 guide 已经创建；下一步是深度审校、补真实项目细节、必要时根据实验数据强化脚本。当前状态：
- `advanced.html` 已新增，导航已接入 RNA-seq 的 Workflow/Documents/FAQ，并作为 rnasplice / differentialabundance 的轻量概览页。
- `nf-core-rnasplice-hpc-guide/` 已新增为独立 guide，使用 `nf-core/rnasplice -r 1.0.4` 和 `-params-file`。
- `nf-core-differentialabundance-hpc-guide/` 已新增为独立 guide，使用 `nf-core/differentialabundance -r 1.5.0` 和 `-params-file`。
- `nf-core-atacseq-hpc-guide/` 已新增并深化为七步 workflow + Documents + FAQ + scripts/templates，使用 `nf-core/atacseq 2.1.2`。
- `nf-core-methylseq-hpc-guide/` 已新增并深化为七步 workflow + Documents + FAQ + scripts/templates，使用 `nf-core/methylseq 4.2.0`。
- `nf-core-smrnaseq-hpc-guide/` 已新增并深化为七步 workflow + Documents + FAQ + scripts/templates，使用 `nf-core/smrnaseq 2.4.1`。
- `nf-core-scrnaseq-hpc-guide/` 已新增并深化为七步 workflow + Documents + FAQ + scripts/templates，使用 `nf-core/scrnaseq 4.2.0`。
- 六个新 standalone guide 和 RNA-seq Advanced 中的 run 脚本默认使用 nf-core `singularity` profile；Phoenix 上可按环境加载对应 Singularity/Apptainer 模块。

## 每个 pipeline 的主题色（各不相同）
RNA-seq 紫 `#6b46c1`｜rnasplice 紫蓝 `#7c3aed`｜differentialabundance 珊瑚 `#d85c45`｜CUT&Run 玫粉 `#bf4d7a`｜ATAC-seq 绿 `#2f7d4a`｜methylseq 琥珀｜smRNA-seq 青｜scRNA-seq 蓝。`rnasplice` 和 `differentialabundance` 是独立 nf-core pipelines，并已有独立 guide 目录；首页不设独立大格，而是作为 RNA-seq 大格里的次级入口按钮，按钮比 RNA-seq 主入口稍小但仍应明显可点击。

## 建指南的规范（全站统一、整洁干净、DRY）
- 命名 `nf-core-<pipeline>-hpc-guide`，和现有两个一致。
- **精简干净版**：核心页面（index 工作流 + documents + faq）+ 适配好的 `scripts/`、`templates/`，不要放大体积 demo 数据。
- 每个新指南复用现有设计语言（同一套 style.css + 该 pipeline 的主题色覆盖），导航栏最右加「← All guides」回 `../combined-guide/index.html`。
- 项目模板只预建用户会填的目录（如 `configs/`、`input/fastq/`、reference/annotation、`logs/`）；`results/`、`work/` 和 pipeline 输出子目录交给 Nextflow 自动创建，避免一堆空预设目录误导用户。
- HPC 项目目录不要用总目录；每个 pipeline 单独用一个有网站辨识度的目录：`easy_rna_seq_projects`、`easy_rnasplice_projects`、`easy_differentialabundance_projects`、`easy_cutandrun_projects`、`easy_atacseq_projects`、`easy_methylseq_projects`、`easy_smrnaseq_projects`、`easy_scrnaseq_projects`。
- 建好后把 hub 首页对应的占位格从 `.soon` 翻成正式 `a.cell` 链接。
- **只用在维护的 pipeline**；nanoseq（已被 Oxford Nanopore EPI2ME wf-* + Dorado 取代）、chipseq（和 CUT&Run 重叠）不做。

## 建设顺序（已确认全部要建）
1. **rnasplice** —— 独立 guide 初稿完成；首页入口在 RNA-seq 大格内。
2. **differentialabundance** —— 独立 guide 初稿完成；首页入口在 RNA-seq 大格内；和现有 `RNA-seq Downstream Workbench` 的分工已写入页面。
3. **ATAC-seq** —— 初稿完成。
4. **methylseq + smRNA-seq** —— 初稿完成；植物小 RNA/RdDM 相关说明仍需结合真实项目继续深化。
5. **scRNA-seq** —— 初稿完成；后续按实际 10x/单核/平台数据再细化。

`fetchngs` 暂不做。

## ATAC-seq 的准确事实（已从 nf-core/atacseq 官方 usage 核实，建 index 用）
- 最新稳定版 2.1.2；用 `-r 2.1.2` 固定版本。
- samplesheet 4 列表头：`sample,fastq_1,fastq_2,replicate`（replicate 从 1 开始；同 sample 同 replicate 的多行=技术重复会自动合并）。用对照做 peak calling 时加 `--with_control` 并加列 `control,control_replicate`。
- 典型命令：`nextflow run nf-core/atacseq -r 2.1.2 --input samplesheet.csv --outdir ./results --genome GRCh37 --read_length 150 -profile singularity`（HPC 用 singularity）。
- 参数建议放 `-params-file params.yaml`；不要用 `-c` 传参数（只用于资源/基础设施调整）。
- 参考基因组最少要 FASTA + GTF；建索引时加 `--save_reference` 复用。植物基因组走自备 FASTA/GTF（非 iGenomes）。
- HPC 提示：`export NXF_OPTS='-Xms1g -Xmx4g'`；nextflow 用 screen/tmux 或 `-bg` 后台跑；固定版本保证可复现。
- 工作流步骤：QC(FastQC) → 接头修剪(Trim Galore) → 比对(BWA) → 过滤(去重/去线粒体/blacklist) → peak calling(MACS2) → consensus peaks + 注释(HOMER) → QC 汇总(MultiQC, 含 TSS/片段长度分布等 ATAC 特有指标)。

## 部署方案（已定，文件已备好，我没法用你的 GitHub 凭据 push）
- 统一成一个 GitHub Pages 仓库（默认名 `nf-core-hpc-guides`）：根 index 跳到 `combined-guide/index.html`，各 guide 作子目录。`rna-seq_guide_agent/` 结构即仓库。
- push 前先删掉各 guide 里的嵌套 `.git`（rnaseq 的 2.9G 已删）。
- 老的 rnaseq 独立链接：把 `OLD_RNASEQ_REPO_index.html` 当老仓库的 index.html，自动重定向到新 hub。细节见 `combined-guide/DEPLOY.md`。

请先确认你能读到 `/Volumes/TyermanLab1/projects/rna-seq_guide_agent/`，然后从「当前首要任务」开始把首页美化成地道蒙德里安风。
