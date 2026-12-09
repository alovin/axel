# Axel（简体中文说明）

> 本文件是上游 [lgalabru/axel](https://github.com/lgalabru/axel) 的简体中文说明，
> 由 fork 维护者补充；功能与命令以英文 [README.md](README.md) 和
> [官方文档](https://axel.md/docs) 为准。原作者署名与 Apache-2.0 许可证见
> [LICENSE](LICENSE)。

**为 Rex 设计的智能体编排：话题与具名智能体，回到终端里。**

```sh
# 两个智能体：一个负责构建，另一个用不同模型评审
axel agent new terra codex
axel agent new opus claude/opus

# 一个话题：terra 干活，然后把 diff 交给 opus
axel thread new --agent terra "给 webhook 发送器加重试，然后请 @opus 评审"
```

在 Rex 里运行 `axel`，或在任意窗格里输入同样的命令。关上笔记本，话题
仍在继续；换一台机器也能接着看。

## 核心概念

### 话题（Threads），不是聊天标签页

一个话题就是一个意图加上围绕它做的一切。它比智能体的进程、窗格和
机器都活得久：可以同时跑好几个，明天再恢复，做完就归档（settle）。
每一次变更都是签名事件，所以不同机器上的副本可以合并。

### 具名智能体（Named agents）

一支专长各异的团队，而不是一个什么都懂的助手。`terra` 带上为你的
技术栈准备的技能负责构建，`opus` 用另一个模型负责评审。每个智能体
有自己的 Ed25519 密钥、权限、预算和收件箱，只加载自己的技能。

```sh
axel agent new opus claude/opus --skills review
axel send "@opus 请评审这个 diff"
```

### 终端，由 Rex 修复

智能体应用纷纷重造终端，因为终端留不住工作、看不出谁在等你、够不到
你其他的机器、甚至滚动都成问题。Rex 把这些都修好了，所以 Axel 只是
窗格里的一个普通程序：话题以纯文本流式输出、像其他内容一样滚动，
状态显示在 Rex 的标签页里。详见[为什么选 Rex](https://axel.md/docs/why-rex)。

### 支持的 harness

Claude Code、Codex、Antigravity、Hermes 等。带上你已经在用的 harness，
在同一个词里选模型：`claude/opus`、`codex`、`antigravity`、
`cursor/sonnet`。Axel 通过 Agent Client Protocol（ACP）驱动 Claude Code
与 Codex（内置适配器，无需 Node），Antigravity、Hermes Agent、OpenCode、
Goose、Cursor、Pi、Oh My Pi、Devin、Grok Build、Kimi Code、Amp、
OpenClaw 则走各自的 ACP 模式；其他 harness 在自己的窗格里运行。
状态来自 hooks 与协议，绝不靠抓取屏幕猜测。

### 一个 Nous 密钥，通吃三家

用 Nous Portal 账号运行智能体，不必分别登录各家。会话的本地代理持有
密钥，智能体永远看不到它；Antigravity 的 Gemini 调用由代理流式翻译，
Claude Code 与 Codex 则直达 Nous 的 Anthropic 与 Responses API。

```sh
axel provider key nous                    # 存入系统钥匙串
axel provider use antigravity nous        # 也支持 claude、codex；native 切回
```

### 看清 token 花在哪

`axel usage` 打开你自己的用量仪表盘：今天、7 天、30 天或全部，
按 token 或估算费用。它给智能体、模型、话题和日期排名，展示你工作
的时段与星期，并用大白话说明开销由什么驱动（缓存命中、上下文与输出
之比、每轮次的模型成本）以及该改什么。它在 Rex 窗格（iPhone 上也行）
或浏览器里打开，只读不写。

### 你其他的机器

尾网（tailnet）上的 Mac mini 就是一台主机。智能体在那里运行，密钥
永不离开家里：主机只拿到每个话题的短期授权。
详见[远程主机](https://axel.md/docs/remote-hosts)。

```sh
axel host add mini
```

### 一份 AXEL.md，通吃所有 harness

项目的上下文与智能体用的技能放在一个文件里，`CLAUDE.md` 与
`AGENTS.md` 都指向它。技能可以是本地文件夹，也可以是 skills.sh 与
GitHub 的链接，并固定在 `AXEL.lock` 中。
详见 [AXEL.md 文件](https://axel.md/docs/axel-md)。

### 自动模式，带守卫

智能体默认不提问直接干活。Axel 的守卫仍会拒绝不可逆命令，预算则
封顶每个智能体的开销。想多一点话语权，就给智能体设更严格的模式。
详见[权限与预算](https://axel.md/docs/policies)。

## 安装

```sh
curl -fsSL https://axel.md/install | sh
```

或用 Homebrew：

```sh
brew install scarce/taps/axel
```

或用 Nix：

```sh
nix run github:scarce/axel
```

然后在 Rex 终端里运行 `axel`。首次运行只问一个问题——你第一个
智能体的名字——其余都取合理默认：它找到的 harness、全部技能、
自动模式。`axel setup --custom` 逐项选择；`axel setup --yes`
什么都不问，适合脚本。`main` 上每个通过 CI 的提交都是一个发布版，
重跑安装脚本或 `brew upgrade` 即可更新。

你需要 [Rex](https://www.superlogical.com/rex) 和一个 harness：
[Claude Code](https://claude.ai/code)、[Codex](https://openai.com/codex)、
[OpenCode](https://opencode.ai)、[Goose](https://goose-docs.ai)、
[Cursor](https://cursor.com/cli) 或
[其他](https://axel.md/docs/installation#harnesses)。
细节见[安装指南](https://axel.md/docs/installation)。

> 安全提示：`curl … | sh` 会直接执行远程脚本。介意的话，先下载脚本
> 通读一遍再运行，或改用 Homebrew / Nix，并核对来源仓库。

## 语言

Axel 的界面文案支持简体中文：按 `AXEL_LANG`、`LC_ALL`、`LC_MESSAGES`、
`LANG` 的顺序检测（macOS 上还会看系统首选语言），译文集中在
[`crates/i18n/translations.yaml`](crates/i18n/translations.yaml)。
例如：

```sh
AXEL_LANG=zh-Hans axel
```

## 文档

- [快速上手](https://axel.md/docs/quick-start)：你的第一个智能体与话题
- [话题](https://axel.md/docs/threads)与[智能体](https://axel.md/docs/agents)
- [智能体协作](https://axel.md/docs/messaging)
- [键盘](https://axel.md/docs/keys)与[命令行](https://axel.md/docs/cli)
- 面向智能体与 LLM：[llms.txt](https://axel.md/llms.txt)、
  [llms-full.txt](https://axel.md/llms-full.txt)

## 开发

```sh
just install    # release 构建，链接到 ~/.local/bin
cargo test --workspace
```

设计见 [`docs/DESIGN.md`](docs/DESIGN.md)，线格式见
[`docs/CONTRACTS.md`](docs/CONTRACTS.md)，网站在 [`web/`](web)。

## 许可证

[Apache-2.0](LICENSE)
