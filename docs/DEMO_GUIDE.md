# Demo Capture Guide (`docs/DEMO_GUIDE.md`)

This beginner-friendly guide walks you through recording a crisp **15–20 second demo GIF** and **3 static screenshots** for `README.md` and `README.ko.md`.

## 1. Recommended Free Tools

- **Windows**: [ScreenToGif](https://www.screentogif.com/) (lightweight, exports clean GIFs directly) or [OBS Studio](https://obsproject.com/)
- **Linux**: [Peek](https://github.com/phw/peek) or OBS Studio

## 2. Capture Settings

- **Capture region**: Right 440px of your primary monitor (including the docked `gemini-dock` sidebar and a slice of your code editor next to it)
- **Frame rate**: `15 FPS` (keeps `demo.gif` under 5 MB while staying smooth)
- **Duration**: `15–20 seconds`

## 3. Step-by-Step 18-Second Demo Script (`docs/assets/demo.gif`)

1. **0–3s (Slide Toggle & Low RAM)**: Press `Alt + Space` to slide `gemini-dock` into view on the right edge; let the top bar (`RAM ~30MB · GPU 0% · CTX %`) stay visible.
2. **3–8s (Drag & Drop + `/skill`)**: Drag a `.rs` file and a `.png` screenshot into the bottom drop zone so the attachment chips appear; type `/` to show the `/skill` autocomplete bar.
3. **8–13s (Security Guard & Diff)**: Run `/run rm -rf /tmp/demo` to trigger the red **Approval Card (`허용 / 거부`)**, click **거부**, then show a file diff with the **`되돌리기 (Undo)`** button.
4. **13–18s (Parallel Swarm)**: Click **`+ 새 워커`** to open a second parallel worker tab and toggle between `[Gemini CLI]` and `[Local API]`.

## 4. Three Static Screenshots

Save these exact filenames into `docs/assets/`:

| File | What to Show |
| :--- | :--- |
| `docs/assets/demo.gif` | Full 15–20s workflow recording |
| `docs/assets/sidebar.png` | Docked right-edge sidebar showing top status bar (`RAM`, `CTX %`, `도킹`, `📌 고정`) |
| `docs/assets/drag_drop.png` | Bottom composer with dropped code + image chips and `/스킬` dropdown |
| `docs/assets/swarm.png` | Multiple swarm worker tabs (`메인`, `워커 1`, `워커 2`) and collapsible tool logs |

## 5. Commit Your Assets

```bash
git add docs/assets/demo.gif docs/assets/sidebar.png docs/assets/drag_drop.png docs/assets/swarm.png
git commit -m "docs: add demo gif and sidebar screenshots"
```
