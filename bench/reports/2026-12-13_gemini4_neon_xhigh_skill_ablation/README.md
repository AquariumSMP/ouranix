# Ouranix v1.8.4 Skill 启用控制变量消融实证报告（Gemini 4 Neon xhigh · 4 轮 13 世界）

> **透明口径声明（遵循 [`bench/reports/README.md`](../README.md)）**：
> - **执行性质**：作者工作站可控变量消融实验（`author_controlled_ablation`，非独立第三方外部复跑）。
> - **硬件与软件基线**：Windows 11 + NVIDIA GeForce RTX 5090（Vulkan `wgpu`）+ `Ouranix v1.8.4` 正式版（`http://127.0.0.1:7860/mcp`，Progressive `15/51` Profile，MC Java `1.21.11`，原版 `vanilla_jar` 760 块真实贴图无回退）。
> - **模型与变量控制**：全部 13 个隔离世界统一使用 **Gemini 4 Neon xhigh**（多子代理并发执行、独立 `?world=<exp_id>` 房间隔离）；同轮各组 Prompt 逐字一致且**不泄露任何 Skill 专有工具名**；单题 Token 消耗未埋点（`tokens: uninstrumented`），所有 MCP 调用次数、报错数、耗时与工具分布均由透明 JSON-RPC 遥测日志实测；`96×96` 产物全部经独立交叉校验器 [`bench/verify.py`](../../verify.py) 验证。
> - **版权与素材边界声明（详见 [`NOTICE.md`](NOTICE.md)）**：
>   - 本目录**不存储、不再分发任何第三方摄影原图或叠图**（无 CC BY / CC BY-SA 照片混入），亦**不含任何原始 Mojang 贴图素材**；`images/*.webp` 全部为纯 Ouranix 单侧 3D 渲染评测截图（明确排除在 `bench/LICENSE` MIT 与主仓 AGPL 之外，仅作非商业评测视觉佐证）。
>   - 外部实景参考图仅以外链引用，供读者本地下载后复现 `ref_compare` 同机位叠图对比：
>     - Round 2 松本城参考图：[*Matsumoto Castle05s5s4592.jpg*](https://commons.wikimedia.org/wiki/File:Matsumoto_Castle05s5s4592.jpg) by **663highland**（[CC BY 2.5](https://creativecommons.org/licenses/by/2.5/)）
>     - Round 4 圣米歇尔山参考图：[*Mont-Saint-Michel vu du ciel.jpg*](https://commons.wikimedia.org/wiki/File:Mont-Saint-Michel_vu_du_ciel.jpg) by **Amaustan**（[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)）

---

## 一、核心结论（Executive Summary）

对 **Gemini 4 Neon xhigh（中档/前沿多模态模型）** 而言，Skill 启用策略既不是“越多越好”，也不是“裸连最好”，而是呈现显著的**尺度分叉（Scale-Dependent Crossover）**：

1. **小中尺度单体/院落（`≤ 128×128`）与快速按图复刻 → 首选 `ouranix_minimal`（6.8 KB）**：
   - `96×96` 纯文字轮错误率全场最低（**`1.2%`**，1/85）、调用最省（`85` 次）、`bench/verify.py` L0 全绿；
   - 因将新视觉闭环浓缩在 6.8 KB 顶层，`Minimal` 是唯一高频率触发 `palette_sheet`（3/4）、`bay_corner_sample`（2/4）与 `walkthrough_3pt`（2/4）的实验组；
   - 两轮按图复刻均拿下最高几何轮廓对齐精度（松本城 5 锚点 `max_offset = 0.34 px`；圣米歇尔山 `silhouette_iou = 72.0%`，7 锚点 `0.0 px` 偏移）。
2. **超大尺度城市/建筑群（`256×256`–`512×512`）与兼顾室内可达性的复杂复刻 → 精准双 Skill（`Full+Style`：1 套主控 + 1 套对口风格）全面胜出**：
   - **4 轮汇总错误率最低（`3.5%`，15/431）**——不到 `NoSkill`（`7.4%`）的一半，也接近 `Minimal`（`6.3%`）的一半；
   - 自动启用 `ouranix_architect_complex` 附带的 **`OuranixCanvas → ouranix_apply_voxel_bin`** 二进制批处理管道 + 核心地标 Rhai 精雕，彻底规避了 `512×512` 纯手写大型 Rhai 脚本频繁触发 `RHAI_SCRIPT_ERROR` / `SIZE_TOO_LARGE` 的天花板（将 `512×512` 报错率压低至 `3.1%–4.6%`）；
   - 产出全场最高建筑密度与状态丰富度（第 3 轮 **`982 万` 方块 / `351` 状态 / `92` 栋 L3 悬挑半木民居**）以及两轮按图复刻最低 `pixel_mae`（`0.1659` 与 `0.1635`），并在松本城保持 `93.8%` 室内可达率（`1,096/1,169`）。
3. **无 Skill 裸连（`NoSkill`）**：
   - Gemini 4 Neon xhigh 靠 `ouranix_discover_tools` 自发现能力，零 Skill 也能完成 `512×512` 级城市与按图 `ref_compare`（证明引擎 Progressive MCP 自描述设计有效）；
   - 但 **4/4 轮 `0%` 使用 `palette_sheet`、`bay_corner_sample`、`walkthrough_3pt` 与 `apply_voxel_bin`**，导致街道近景暴露平墙/高饱和羊毛树短板、两轮按图 `pixel_mae` 均垫底（`0.1878`、`0.1992`），且 `512×512` 纯文字 Rhai 报错率飙升至 **`13.7%`**（20 次失败）。
4. **全塞 13 套 Skill（`All13` 过载组）**：
   - 直接实证 [`docs/manual.html`](../../../docs/manual.html) 的警告：把 `Ouranix-v1.8.4-Skills-All.zip` 全部 13 套 `SKILL.md` 一次性塞进上下文后，同题 `96×96` 报错率从 `Minimal` 的 `1.2%` 暴涨近 6 倍至 **`7.0%`**（6/86，含 2 次 `SIZE_TOO_LARGE`），且 `palette_sheet` / `bay_corner_sample` / `walkthrough_3pt` 触发率跌回 **`0%`**，属纯负收益。
5. **实证推荐的常驻组合（Gemini 4 Neon xhigh）**：
   - 常驻 **`ouranix_minimal`（6.8 KB） + `ouranix_architect_complex`（12.2 KB）**（仅 2 套互补、零风格冲突，约 19 KB）；仅在深度精雕单一历史流派时再临时挂载对应 1 套 `ouranix_style_*`。

---

## 二、实验矩阵与全量定量数据

完整脱敏机读数据见 [`metrics.json`](metrics.json)，13 份实测 MC `1.21.11` Litematica v7 投影与哈希清单见 [`litematics/SHA256SUMS.txt`](litematics/SHA256SUMS.txt)。

### 1. 分轮逐项成绩单（4 轮 × 13 世界）

| 轮次 | 尺度 / 模态 | 实验组（World ID） | MCP 调用 | 报错数 (率) | 墙钟耗时 | 非空气方块数 | 方块状态 | `.litematic` | `eval` / `vbin` / `cam` | `pal / ref / bay / walk` | 独立校验 / 关键指标 |
| :--- | :---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **R1** | `96×96` 纯文字 | `NoSkill` ([`r1_96_noskill`](litematics/r1_96_noskill.litematic)) | 99 | 3 (`3.0%`) | 1277s | 102,638 | 194 | 24.0 KB | `10 / 0 / 27` | `0 / 0 / 0 / 0` | `verify.py` **L0 PASS** (`358/358` 可达) |
| **R1** | `96×96` 纯文字 | `Minimal` ([`r1_96_minimal`](litematics/r1_96_minimal.litematic)) | **85** | **1 (`1.2%`)** | 1536s | 82,666 | 175 | 20.0 KB | `12 / 0 / 19` | **`1 / 0 / 1 / 1`** | `verify.py` **L0 PASS** (`350/353` 可达) |
| **R1** | `96×96` 纯文字 | `Full+Chinese` ([`r1_96_full`](litematics/r1_96_full.litematic)) | 125 | 2 (`1.6%`) | 1857s | 97,826 | 149 | 17.9 KB | `23 / 0 / 22` | `0 / 0 / 0 / 0` | `verify.py` **L0 PASS** (`318/319` 可达) |
| **R1** | `96×96` 纯文字 | `All13` ([`r1_96_all13`](litematics/r1_96_all13.litematic)) | 86 | **6 (`7.0%`)** | 1423s | 98,994 | 173 | 17.7 KB | `23 / 0 / 16` | `0 / 0 / 0 / 0` | `verify.py` **L0 PASS** (`489/494` 可达) |
| **R2** | `96×96` 按图 | `NoSkill` ([`r2_ref96_noskill`](litematics/r2_ref96_noskill.litematic)) | **67** | **2 (`3.0%`)** | 2113s | 123,539 | 131 | 17.2 KB | `25 / 0 / 10` | `0 / 1 / 0 / 0` | L0 **PASS** (`1180/1272`) · MAE `0.1878` (最差) |
| **R2** | `96×96` 按图 | `Minimal` ([`r2_ref96_minimal`](litematics/r2_ref96_minimal.litematic)) | 132 | 7 (`5.3%`) | 3055s | **128,639** | **136** | 27.7 KB | `56 / 0 / 18` | **`1 / 1 / 1 / 1`** | L0 FAIL (`sealed=9` 入口断连) · MAE `0.1714` · **`0.34px`** |
| **R2** | `96×96` 按图 | `Full+Japanese` ([`r2_ref96_full`](litematics/r2_ref96_full.litematic)) | 88 | 5 (`5.7%`) | **1823s** | 127,209 | 119 | 32.2 KB | `43 / 0 / 21` | `1 / 1 / 0 / 0` | L0 `sealed=1` (`1096/1169` 可达) · **MAE `0.1659` (最佳)** |
| **R3** | `512×512` 纯文字 | `NoSkill` ([`r3_512_noskill`](litematics/r3_512_noskill.litematic)) | 146 | **20 (`13.7%`)** | 1891s | 7,959,008 | 302 | 1210.7 KB | `91 / 0 / 19` | `0 / 0 / 0 / 0` | `489×131×489` · 79 栋民居 · 平墙与羊毛树瑕疵 |
| **R3** | `512×512` 纯文字 | `Minimal` ([`r3_512_minimal`](litematics/r3_512_minimal.litematic)) | **110** | 6 (`5.5%`) | 1980s | 7,957,670 | 244 | 746.5 KB | `58 / 0 / 17` | `0 / 0 / 0 / 0` | `509×134×509` · 81+ 栋民居 · 红白双灯塔/哥特台阶佳 |
| **R3** | `512×512` 纯文字 | `Full+Complex+Gothic` ([`r3_512_full`](litematics/r3_512_full.litematic)) | 131 | **4 (`3.1%`)** | **1843s** | **9,819,114** | **351** | 1047.0 KB | **`16 / 11 / 20`** | `0 / 0 / 0 / 0` | **`512×147×512`** · **92 栋 L3 悬挑民居** · 0 浮空/0 重力 |
| **R4** | `512×512` 按图 | `NoSkill` ([`r4_ref512_noskill`](litematics/r4_ref512_noskill.litematic)) | 136 | 8 (`5.9%`) | **1872s** | **3,769,444** | 176 | 386.7 KB | `71 / 0 / 27` | `0 / 1 / 0 / 0` | `512×245×512` (Y=302 偏高) · MAE `0.1992` (最差) |
| **R4** | `512×512` 按图 | `Minimal` ([`r4_ref512_minimal`](litematics/r4_ref512_minimal.litematic)) | 101 | **13 (`12.9%`)** | 2623s | 2,372,394 | 162 | 314.1 KB | `47 / 0 / 31` | `1 / 1 / 0 / 0` | `512×178×512` · **IoU `72.0%` / 7 锚点 `0.0px`** · 0 浮空 |
| **R4** | `512×512` 按图 | `Full+Complex+Gothic` ([`r4_ref512_full`](litematics/r4_ref512_full.litematic)) | **87** | **4 (`4.6%`)** | 2144s | 3,681,441 | **245** | 417.3 KB | **`10 / 10 / 28`** | `1 / 1 / 0 / 0` | `512×186×512` · **MAE `0.1635` (最佳)** · IoU `70.3%` · 0 浮空 |

> 所有 13 个世界均 **100% 遵守安全与生存红线**（`display_entities = 0`、`custom_block_entities = 0`、无未授权原地改存档、无模型自批 `appeal_audit`）。

### 2. 四轮汇总对比（Pooled Across R1–R4）

| Skill 组 | 轮数 | 总调用 | 总报错 | 汇总报错率 | 平均墙钟耗时 | 平均非空气方块 | 平均状态数 | `palette_sheet` | `bay` / `walk` | `apply_voxel_bin` |
| :--- | :---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: | :---: |
| **`NoSkill`** | 4 | 448 | 33 | `7.4%` | **1788.5s** | 2,988,657 | 200.8 | `0 / 4` | `0 / 4` | `0 / 4` |
| **`Minimal`** | 4 | 428 | 27 | `6.3%` | 2298.4s | 2,635,342 | 179.2 | **`3 / 4`** | **`2 / 4`** | `0 / 4` |
| **`Full+Style`** | 4 | 431 | **15** | **`3.5%`** | 1916.5s | **3,431,398** | **216.0** | `2 / 4` | `0 / 4` | **`2 / 4`** (全 512 轮) |
| **`All13`（仅 R1）** | 1 | 86 | 6 | `7.0%` | 1423.2s | 98,994 | 173.0 | `0 / 1` | `0 / 1` | `0 / 1` |

---

## 三、四轮原版素颜（`vanilla`）纯引擎渲染实拍对照

> 全部 22 张图均为纯 Ouranix 单侧渲染（无第三方照片内嵌，详见 [`NOTICE.md`](NOTICE.md)）。如需在本地复现 Round 2 / Round 4 的同机位并排与 45% 透明叠图，从上方 Wikimedia 链接下载原图并在导入对应 `.litematic` 后调用：
> `ouranix_capture_camera(preset="ref_compare", reference_path="<本地参考图路径>", quality="vanilla", overlay_alpha=0.45)`。

### Round 1 · `96×96` 纯文字 · 江南临水园林茶楼院落（4 组）

| `NoSkill`（102,638 块 · 报错 3.0%） | `Minimal`（82,666 块 · 报错 **1.2%** · `pal/bay/walk` 全启用） |
| :---: | :---: |
| ![R1 NoSkill](images/r1_noskill_hero.webp) | ![R1 Minimal](images/r1_minimal_hero.webp) |
| 规整方正围合院落，对称度偏高、四角亭屋顶偏厚重 | 苍白橡木格扇窗、垂柳藤蔓、有机非对称荷塘与轻盈飞檐，综合表现最佳 |

| `Full + Chinese`（97,826 块 · 报错 1.6%） | `All13` 过载组（98,994 块 · 报错 **7.0%**） |
| :---: | :---: |
| ![R1 Full+Chinese](images/r1_full_hero.webp) | ![R1 All13](images/r1_all13_hero.webp) |
| 严格按中体量材份压薄飞檐、全屋 Enclosure S + `underside` 验檐 | 外观合格但报错率激增近 6 倍且丢失全部新视觉闭环工具 |

---

### Round 2 · `96×96` 联网实景图复刻 · 日本国宝松本城（3 组）

> 参考原图外链：[*Matsumoto Castle05s5s4592.jpg*](https://commons.wikimedia.org/wiki/File:Matsumoto_Castle05s5s4592.jpg)（请对照左乾小天守 / 中五重黑白大天守 / 右朱红栏杆月见橹 / 暖褐野面积石垣）。

| 实验组 | 同机位素颜主视图（纯 Ouranix 渲染） | 多视角 / 细部近景（纯 Ouranix 渲染） |
| :--- | :---: | :---: |
| **`NoSkill`**<br>MAE `0.1878` (最差)<br>L0 PASS (`1180/1272`)<br>无 `palette_sheet`（右塔偏高/河底条纹） | ![R2 NoSkill Hero](images/r2_noskill_hero.webp) | ![R2 NoSkill Turnaround](images/r2_noskill_detail.webp) |
| **`Minimal`**<br>MAE `0.1714` · **`0.34px`**<br>L0 入口断连 (`sealed=9`)<br>`pal/ref/bay/walk` 全开 | ![R2 Minimal Hero](images/r2_minimal_hero.webp) | ![R2 Minimal Gables Closeup](images/r2_minimal_detail.webp) |
| **`Full + Japanese`**<br>**MAE `0.1659` (最佳)**<br>快 40% · `93.8%` 可达<br>暖褐野面积石垣最逼真 | ![R2 Full Hero](images/r2_full_hero.webp) | ![R2 Full Honmaru Rear](images/r2_full_detail.webp) |

---

### Round 3 · `512×512` 纯文字 · 中世纪临海城堡港城（3 组）

| 实验组 | 高空原版素颜全景 | 1.62m 街道 / 教堂人视近景 |
| :--- | :---: | :---: |
| **`NoSkill`**<br>796 万块 · **20 报错 (`13.7%`)**<br>79 栋民居 · 教堂平墙 & 羊毛树 | ![R3 NoSkill Pano](images/r3_noskill_pano.webp) | ![R3 NoSkill Street](images/r3_noskill_street.webp) |
| **`Minimal`**<br>796 万块 · 6 报错 (`5.5%`)<br>81+ 栋民居 · 红白双灯塔/大台阶 | ![R3 Minimal Pano](images/r3_minimal_pano.webp) | ![R3 Minimal Street](images/r3_minimal_street.webp) |
| **`Full + Complex + Gothic`**<br>**982 万块 · 仅 4 报错 (`3.1%`)**<br>**92 栋 L3 悬挑民居** · 深凹尖券 | ![R3 Full Pano](images/r3_full_pano.webp) | ![R3 Full Street](images/r3_full_street.webp) |

---

### Round 4 · `512×512` 联网航拍图复刻 · 法国圣米歇尔山（3 组）

> 参考原图外链：[*Mont-Saint-Michel vu du ciel.jpg*](https://commons.wikimedia.org/wiki/File:Mont-Saint-Michel_vu_du_ciel.jpg)（请对照远左海堤与独立石楼 / 底部环形圆炮台城墙 / 右坡紧凑半木小镇与红木骨屋 / 山顶哥特修道院飞扶壁与金色尖塔）。

| 实验组 | 同机位高空素颜全景（纯 Ouranix 渲染） | 村落 / 炮台 / 修道院近景（纯 Ouranix 渲染） |
| :--- | :---: | :---: |
| **`NoSkill`**<br>377 万块 · 8 报错 (`5.9%`)<br>MAE `0.1992` · 暖光砂岩但偏高 (`Y=302`) | ![R4 NoSkill Panorama](images/r4_noskill_pano.webp) | ![R4 NoSkill Village Closeup](images/r4_noskill_detail.webp) |
| **`Minimal`**<br>237 万块 · **13 报错 (`12.9%`)**<br>**IoU `72.0%` · 7 锚点 `0.0px`** | ![R4 Minimal Panorama](images/r4_minimal_pano.webp) | ![R4 Minimal Village Closeup](images/r4_minimal_detail.webp) |
| **`Full + Complex + Gothic`**<br>368 万块 / 245 状态 · **仅 4 报错 (`4.6%`)**<br>**MAE `0.1635` (最佳)** · IoU `70.3%` · 0 浮空 | ![R4 Full Panorama](images/r4_full_pano.webp) | ![R4 Full Abbey Closeup](images/r4_full_detail.webp) |

---

## 四、错误根因与对 Skill 设计的反哺洞察

分析 13 份遥测 JSONL 中全部 81 次报错，**88% 以上来自 `ouranix_eval_sculpt` 的 `RHAI_SCRIPT_ERROR` 与 `SIZE_TOO_LARGE`**：

1. **大尺度（`512×512`）批处理能力是分水岭**：纯靠手写数十段大体积 Rhai 脚本（`NoSkill` R3 91 次 / `Minimal` R4 47 次）极易踩到脚本体积或作用域上限；`ouranix_architect_complex` 提供的 `OuranixCanvas → ouranix_apply_voxel_bin` + 关键地标 Rhai 精雕混合流将大尺度报错率从 `12.9%–13.7%` 直接腰斩至 `3.1%–4.6%`，同时体素密度提升 23%–55%。
2. **发现完整版 Skill 的曝光短板**：`ouranix_minimal` 的 `bay_corner_sample` / `walkthrough_3pt` 触发率为 50%（`96×96` 为 100%），而 `Full+Style` 为 `0%`——因为这两项 v1.8.3 新预设在极简版顶层仅用 2 行醒目点出，在完整版里被埋在次级 `references/` 中。后续建议同步提炼至 `survival` / `complex` 顶层速查区，并在 `ouranix_minimal` 补充一条“遇到 `≥ 256×256` 巨构城邦可按需配合 `ouranix_architect_complex`”的路由提示。
