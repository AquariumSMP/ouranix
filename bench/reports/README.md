# External Third-Party Benchmark Reports (`bench/reports/`)

欢迎在**你自己的机器、模型和 Agent 栈**上独立复跑 Ouranix 评测，并把完整原始报告提交到这里。哪怕通过率更低、耗时更长，或者暴露了新缺陷，同样欢迎。

> 截至目前，[`BENCHMARK.md`](../../BENCHMARK.md) 中收录的 20 题 `suite_v1` 与 1M/10M 性能基线均由作者本人执行。独立的外部复跑数据是验证“可复现性”与定位真实短板最稀缺的资产。

## 你可以提交哪两类复跑？

1. **20 题（或社区 `tasks/`）Agent 交付复跑**：
   ```bash
   python bench/eval_agents.py \
       --suite examples/tasks/suite_v1 \
       --runs /path/to/your_manifest.json \
       --out-md bench/reports/YYYY-MM-DD_<handle>_<model>/report.md \
       --out-json bench/reports/YYYY-MM-DD_<handle>_<model>/report.json
   ```
2. **本机大世界 1M / 10M 性能与 GPU/CPU 对比复跑**（尤其欢迎普通笔记本、MacBook M 系列、核显或纯 CPU 机器的数据）：
   ```bash
   python scripts/bench_large_world.py \
       --bin target/release/ouranix \
       --scales 1m \
       --out bench/reports/YYYY-MM-DD_<handle>_perf/large_world_benchmark.json
   ```

## 提交目录规范

在 `bench/reports/` 下新建目录：`YYYY-MM-DD_<your-handle>_<model-or-machine>/`，包含：

- `README.md`（从 [`TEMPLATE.md`](TEMPLATE.md) 复制填写：真实硬件、OS、Ouranix 版本/Commit、模型、接口 Profile、使用的 Skill、完整运行命令、失败或掉分分析）。
- 自动生成的原始机读文件：`report.json` / `report.md` / `manifest.json`（或 `large_world_benchmark.json`）。
- `.litematic` 原始产物建议视体积择优附带或放外部可公开验证链接（单个文件避免超过 GitHub 限制）。

## 口径原则

- **如实标注未埋点项**：若未统计 Token 消耗，填 `0` 并注明 `uninstrumented`；区分实测值与估算值。
- **禁止挑樱桃**：哪怕只跑了前 5 题，也请在 `README.md` 明确写 `5/20`，不要隐藏失败题。

## 已收录报告索引

| 日期 | 报告目录 | 口径说明 | 核心内容 |
| :--- | :--- | :--- | :--- |
| `2026-12-13` | [`2026-12-13_gemini4_neon_xhigh_skill_ablation/`](2026-12-13_gemini4_neon_xhigh_skill_ablation/README.md) | `author_controlled_ablation`（作者自跑消融，非第三方复跑；`tokens: uninstrumented`） | `Ouranix v1.8.4` × Gemini 4 Neon xhigh 4 轮 13 世界 Skill 控制变量实验（`96×96` & `512×512` × 纯文字 & 联网按图复刻，附 22 张纯引擎素颜 WebP、13 份 `.litematic`、`metrics.json` 与 `NOTICE.md`） |

## L3 盲评平台脚本完整性与复跑清单

公开部署的 L3 20 题人工盲评脚本 [`scripts/blind_eval_web.py`](../../scripts/blind_eval_web.py) 及其渲染清单的 SHA-256 锚点与改后必跑 Checklist 固定记录在 [`BLIND_EVAL_CHECKLIST.md`](BLIND_EVAL_CHECKLIST.md) 中，并由 `scripts/check_docs_sync.py` 在 CI 中强制核对。每次修改盲评脚本后必须重跑清单并刷新哈希，再提交结果报告或更新线上实例。
