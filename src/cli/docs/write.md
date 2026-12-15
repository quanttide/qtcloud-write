# write.rs — 表达审计

## 职责

`material write`：判这段文字有没有按它该有的样子讲清楚——先看体裁、读者、主题三轴，再看空话、口号、指路、结构四层。命令与契约自 `qtfounder write` 整体迁入（qtfounder 侧已下线），判断层未改。

## 画像

| 画像 | 决定什么 | 可取值 |
|---|---|---|
| 体裁 | 骨架与禁区 | default、design、roadmap、readme、insight、review |
| 读者 | 内部标识能多密、要不要对读者说话 | human、agent、maintainer、default |
| 主题 | 哪些词必须先定义 | game、cli、writing、default |

声明方式：front matter 写 `genre:`、`audience:`、`topic:`，或命令行 `--genre`、`--audience`、`--topic`。都没给时体裁按文件名推断，读者与主题用 default。`--profiles` 列出契约里现有的画像。

## 四层句子形态

所有文档都跑，不区分画像：空话按整篇密度判；口号与指路逐行报（代码块不算）；结构报一级标题、标题跳级与长文分节。

## 典型调用

```sh
material write docs                       # 审一个目录
material write docs/README.md            # 审单文件
material write docs --genre design --audience maintainer
material write docs --kind slogan        # 只看一层
material write --profiles                # 列画像，不审文件
material write review docs/index.md      # 读者评审骨架 + 卡点
echo "L14 那句我没读懂" | material write review docs/index.md --record --user carol
material write review docs/index.md --experiences   # 列已记的读者体会
```

## 退出码与 JSON

| 码 | 含义 |
|---|---|
| 0 | 无命中（或 `--profiles`、`--experiences` 正常输出） |
| 1 | 有命中 |
| 2 | 用法或环境错：参数不认识、契约读不了、层名写错 |
| 3 | 目标缺席：路径不存在（`write review`） |

`--json` 输出 `{"scanned_files", "findings": [...]}`，`line` 为 `null` 表示文件级命中；`kind` 取七类 `empty`、`slogan`、`reference`、`structure`、`genre`、`audience`、`topic`。

## 契约

TOML，先画像后句子，路径 `src/cli/src/write/default-contract.toml`。查找顺序：`--rules` → 环境变量 `QTCLOUD_WRITE_CONTRACT` → 从当前目录逐级往上找 `src/write/default-contract.toml` → 用户级 `~/.config/qtcloud-write/write/`。三层都空就报错，不内置兜底。画像与阈值改契约，不改判断层；正则写不对在读契约阶段直接报错。

## 读者体会

`write review --record/--experiences` 读写 `<数据根>/review/experiences.json`，与 qtfounder 的 `code review` **共用同一文件**，靠 `domain`（`write`／`code`）区分；数据根解析也与 qtfounder 一致（`QTFOUNDER_DATA` → `$XDG_DATA_HOME/qtfounder` → `~/.local/share/qtfounder`），已记的体会不因迁移丢失。

## 分工

词与句归 qtfounder 的 `language`，表格与列表归 `docs`，`write` 管画像与表达。三层都跑时，同一处只改一次。
