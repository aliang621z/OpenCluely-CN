# SenseVoice-small 对比：为什么继续用 X-ASR 480 ms（2026-12-20）

v2.0.3-cn.3 的实时字幕选的是 X-ASR 480 ms。随后有用户问：FunAudioLLM 的
SenseVoice 是否更快、更准？这里把两者的同一批实测结果和取舍记录下来。

## 测试口径

- 语料、参考文本与 v2.0.3-cn.3 完全相同：24 条 16 kHz 单声道 TTS 音频（中文 7、英文 7、
  中英混合 10），共 128.9 秒；参考文本是 edge-tts 的输入原文。
- **SenseVoice-small**：`sherpa-onnx-sense-voice-zh-en-ja-ko-yue-int8-2025-09-09`
  （234 M 参数离线模型，`model.int8.onnx` 239,233,841 字节 + `tokens.txt` 315,894 字节），
  sherpa-onnx 2.0.4 Python / ONNX Runtime，CPU 2 线程，`language="auto"`、`use_itn=True`。
- **X-ASR 480 ms**：`sherpa-onnx-x-asr-480ms-streaming-zipformer-transducer-zh-en-punct-int8-2026-06-05`，
  同样 CPU 2 线程。Whisper small.q5_1 的 Vulkan 数据来自 v2.0.3-cn.2。
- CER 统一转小写、去标点与空格后按字符计；`完全一致` 指归一化后的整句逐字符相同。
  `RTF = 解码耗时 / 音频时长`，越小越快。

## 同一批 24 条的实测

| 指标 | Whisper small q5_1（Vulkan，auto） | X-ASR 480 ms（CPU ×2） | SenseVoice-small int8（CPU ×2） |
| :-- | --: | --: | --: |
| 纯中文 CER / 完全一致 | 0% / 7-7 | 0% / 7-7 | 0% / 7-7 |
| 纯英文 CER / 完全一致 | 0% / 7-7 | 0% / 7-7 | 0% / 7-7 |
| 中英混合 字符错误率 CER | 5.98% | **1.91%** | 3.59% |
| 中英混合 整句完全一致 | 1 / 10 | **8 / 10** | 7 / 10 |
| 中英混合 token WER（仅参考） | 6.63% | 8.16% | 4.08% |
| 说话时的中间字幕 | 无 | **有，每 ~480 ms 一版** | 无（整段离线模型） |
| 首次出字（相对音频起点，中位） | —（VAD 判停后整段推理） | **0.64 s** | —（必须等整句说完） |
| 整段解码耗时（中位） | 0.447 s（Vulkan，VAD 之后） | 0.155 RTF | 0.618 s（RTF 0.109，整段结束后才开始） |
| 说话结束后拿到最终文字 | VAD 等待 + 推理 | **约 0.14 s（中位）** | 约 0.62 s（中位） |

说明：

- X-ASR 的 token WER 反而更高，是因为它会原样把 `API / gRPC / CI/CD` 拆成
  `A P I / G R P C / C I C D`；应用内 `normalize_xasr_text()` 已把这些单字母缩写合并，
  CER / 完全一致 是不依赖拆分的保守口径。SenseVoice 不拆缩写，token WER 更低。
- SenseVoice 在**整段音频的纯解码速度**上更快（RTF 0.109 对 0.155），中英纯语种同样 100% 正确；
  但它是**非流式离线模型**：要把整句录音喂完才开始识别，说话过程中没有 partial，且中英混合的
  实质错误更多（3.59% 对 1.91%，完全一致 7/10 对 8/10）。
- 面试场景的主要抱怨是「说话时看不到字、要等很久」：X-ASR 能在说话开始约 0.64 s 后就逐段出字，
  SenseVoice 要把整句话说完再等约 0.6 s 才给一次性结果。因此 **v2.0.3-cn.4 保留 X-ASR 480 ms
  为推荐流式引擎，不换 SenseVoice**。
- SenseVoice 的混合句实测错法（去掉大小写/标点后）：`mix_03` 把 `Redis` 识别成 `readis`、
  `cache avalanche` 成 `cash ever`；`mix_04` `JavaScript、TypeScript、React` 成
  `javascripttaxscript和react`；`mix_06` `designer` 漏尾部、`cross-functional` 去连字符。
  X-ASR 480 只有两处实质错误：`cache avage`（avalanche）、`Text Script`（TypeScript）。
- 以上为**合成 TTS 小样本**（没有真实口音、噪声、抢话），只能用于同一条件下的相对比较，
  不代表对所有人、所有麦克风都成立。SenseVoice 仍可作离线批处理场景的候选项。

## 数据与复现

- 原始分数：`E:\dsh\2026-12-09_e3214ab2\asr_scores_all.json`（本机工作区）；
  SenseVoice 逐句输出：`D:\DSH-Lab\logs\sensevoice_bench_t2.txt`。
- 脚本：`sensevoice_bench.py`（SenseVoice 离线推理）、`score_all_asr.py`（打分）、
  `xasr_bench.py`（X-ASR 流式基准）都在 `E:\dsh\2026-12-09_e3214ab2\`。
