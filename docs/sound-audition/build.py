from pathlib import Path
import base64
import html

HERE = Path(__file__).resolve().parent
SOUNDS = HERE / "sounds"

groups = [
    (
        "提醒音色",
        "弹出提醒卡片时使用；一次性提醒固定使用「清泉」。R3、R4 已换成新的清脆灵动版。",
        [
            ("R1", "清泉", "reminder-01-qingquan.wav", "默认：喝水提醒；编辑器可选用"),
            ("R2", "风铃", "reminder-02-fengling.wav", "默认：护眼休息；编辑器可选用"),
            ("R3", "冰铃", "reminder-03-bingling.wav", "新音色：清脆上行的三连冰铃 · 默认久坐拉伸"),
            ("R4", "星点", "reminder-04-xingdian.wav", "新音色：轻快跳亮的高音星点 · 编辑器可选"),
        ],
    ),
    (
        "任务操作音效",
        "在今日清单和编辑表单里操作时使用的小音效。",
        [
            ("T1", "添加任务", "task-01-add.wav", "添加一条任务 / 新增内容时"),
            ("T2", "标星", "task-02-star.wav", "给任务点亮星标时"),
            ("T3", "完成任务", "task-03-complete.wav", "勾选完成一项任务时"),
            ("T4", "删除", "task-04-delete.wav", "新音色：轻脆短促的两声删除音"),
            ("T5", "提示错误", "task-05-error.wav", "填写不完整、校验不通过时"),
            ("T6", "开关打开", "task-06-toggle-on.wav", "新：设置开关 / 启用开关由关变开时"),
            ("T7", "开关关闭", "task-07-toggle-off.wav", "新：设置开关 / 启用开关由开变关时"),
            ("X1", "任务操作组合（试听用）", "task-09-preview.wav", "设置页「任务操作」播放按钮的试听组合；不是单独的提示音"),
        ],
    ),
]

rows = []
for title, desc, items in groups:
    rows.append(f'<section><h2>{html.escape(title)}</h2><p class="group-desc">{html.escape(desc)}</p>')
    for code, name, filename, note in items:
        wav = (SOUNDS / filename).read_bytes()
        b64 = base64.b64encode(wav).decode("ascii")
        rows.append(
            '<div class="sound">'
            f'<div class="code">{html.escape(code)}</div>'
            '<div class="meta">'
            f'<div class="name">{html.escape(name)}</div>'
            f'<div class="note">{html.escape(note)}</div>'
            '</div>'
            f'<audio controls preload="none" src="data:audio/wav;base64,{b64}"></audio>'
            '</div>'
        )
    rows.append("</section>")

page = """<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>此刻 / MOMENT — 提示音试听</title>
<style>
:root { --cream:#fdfaf6; --card:#ffffff; --line:#eadfd3; --ink:#2c2622; --soft:#6e6157; --muted:#998b7f; --accent:#f26b38; --accent-soft:#ffeadf; --accent-strong:#c64c1f; }
* { box-sizing:border-box; }
body { margin:0; background:var(--cream); color:var(--ink); font:15px/1.6 "Microsoft YaHei UI","Segoe UI",sans-serif; }
main { max-width:880px; margin:0 auto; padding:42px 24px 60px; }
.brand { display:flex; align-items:center; gap:14px; margin-bottom:8px; }
.mark { width:46px; height:46px; border-radius:15px; background:linear-gradient(135deg,#f67742,#e45a25); display:grid; place-items:center; color:white; font-weight:800; font-size:22px; }
h1 { font-size:30px; line-height:1.2; margin:0; letter-spacing:.01em; }
.sub { margin:4px 0 0; color:var(--soft); font-size:13px; }
.lead { margin:22px 0 26px; color:var(--soft); max-width:760px; }
.lead b { color:var(--ink); }
.howto { background:var(--accent-soft); border:1px solid #ffd5c0; border-radius:16px; padding:16px 20px; margin:24px 0 30px; }
.howto strong { color:var(--accent-strong); }
.howto code { background:#fff8; border-radius:6px; padding:1px 6px; font-family:Consolas,"Cascadia Mono",monospace; font-size:13px; }
section { background:var(--card); border:1px solid var(--line); border-radius:22px; padding:20px 22px 10px; margin:16px 0; box-shadow:0 8px 30px rgba(82,52,32,.05); }
h2 { margin:4px 0 2px; font-size:20px; }
.group-desc { margin:0 0 12px; color:var(--muted); font-size:13px; }
.sound { display:grid; grid-template-columns:54px 1fr minmax(250px, 38%); gap:14px; align-items:center; border-top:1px solid var(--line); padding:13px 0; }
.code { display:inline-block; text-align:center; font:700 13px Consolas,"Cascadia Mono",monospace; color:var(--accent-strong); background:var(--accent-soft); border-radius:9px; padding:5px 0; }
.name { font-weight:700; font-size:15px; }
.note { color:var(--soft); font-size:12.5px; line-height:1.45; }
audio { width:100%; height:36px; }
footer { color:var(--muted); font-size:12.5px; margin-top:24px; }
@media (max-width:660px) { .sound { grid-template-columns:48px 1fr; } .sound audio { grid-column:2; width:100%; } }
</style>
</head>
<body>
<main>
<div class="brand"><div class="mark">◷</div><div><h1>此刻 / MOMENT — 全部提示音</h1><div class="sub">试听页 · 默认设置 64% 音量 · 离线可用</div></div></div>
<p class="lead">这里有当前版本会播放的 <b>全部 11 个提示音</b>（4 个提醒音色 + 7 个任务/界面操作音效），以及 1 条组合试听。请戴好耳机或打开声音，逐条点 ▶ 试听；这些是程序真实合成并用于提醒的音频，不是另做的示例。</p>
<div class="howto">
<strong>这一版已按上一轮意见调整：</strong>删除了原 T8「轻触反馈」，所有使用它的地方（星期选择、展开/折叠、主题/强调色选择、音量条等）现在都是静音；其余音色保持不变。<br>
<strong>如还要继续调整，请按编号回复：</strong>例如 <code>R1、T2 要替换；T5 不要提示音；其余保留。</code> 也可以补一句希望的新风格。
</div>
__ROWS__
<footer>R = 提醒音色；T = 任务操作/界面音效；X1 是组合试听，不是单独提示音。提醒音色可在「周期提醒 → 编辑 → 提示音」里更换；全局提示音开关和音量在「设置 → 提示音」。提示音的改动只影响之后的新版本，试听页与程序使用同一套合成代码。</footer>
</main>
</body>
</html>
"""

out = HERE / "index.html"
out.write_text(page.replace("__ROWS__", "\n".join(rows)), encoding="utf-8")
print(out, out.stat().st_size)
