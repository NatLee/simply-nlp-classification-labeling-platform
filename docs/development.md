[回到 README](../README.md)

# 開發

後端是 Rust（axum＋SQLite），前端是 React＋Tailwind CSS，整套打包成一個 Docker 映像檔。

## 架構

```mermaid
flowchart LR
  subgraph browser["瀏覽器"]
    ui["React 介面<br/>標注、資料、統計、設定"]
  end
  subgraph image["Docker 映像檔（一個容器）"]
    api["Rust 後端（axum）<br/>/api"]
    db[("SQLite<br/>labels.db")]
    media[["圖片、音訊<br/>data/media/"]]
  end
  llm{{"AI 服務（選用）<br/>Claude API 或 OpenAI 相容<br/>（OpenAI、Ollama、vLLM、LM Studio）"}}
  ui -- "HTTP（JSON、檔案上傳）" --> api
  api --> db
  api --> media
  api <-- "送：說明、資料、圖片<br/>回：值、信心、理由" --> llm
```

## 開發

```
src/
  api/   Rust 後端（axum + sqlx + SQLite）
  web/   React 前端（Vite + TypeScript + Tailwind CSS）
docs/
  api.md        HTTP API 規格
  pitfalls.md   踩坑紀錄
  images/       封面和截圖（src/hero.html 是封面的原始檔）
examples/       範例檔（匯入頁可以下載，也會編進執行檔）
```

後端（需要 stable 版 Rust）：

```bash
cd src/api
cargo run          # http://localhost:5000，資料存在 src/api/data/
cargo test         # 單元測試＋整合測試（AI 服務用本機假伺服器模擬；登入的測試在 tests/auth.rs）
```

從 repo 根目錄執行 `cargo run --manifest-path src/api/Cargo.toml` 時，會直接提供 `src/web/dist` 裡編好的前端。

前端（需要 Node 22 以上和 pnpm 10）：

```bash
cd src/web
pnpm install
pnpm dev           # http://localhost:5173，/api 會轉給 5000 的後端
pnpm test          # vitest：主要流程和表單邏輯
pnpm build         # 輸出到 src/web/dist
```

## 版本紀錄

- **2.0.0（2026-11）**：用 Rust＋React 重寫，打包成一個 Docker 映像檔。標注結構可以設定、支援圖片和音訊、多位標注者和一致性統計、AI 輔助標注（Claude API 或 OpenAI 相容）、更多匯入匯出格式、選用的內建登入。舊版的功能都保留，舊的 `emoLabel.db` 可以匯入。改用 MIT 授權。
- **1.x（2019–2023）**：Flask 版（`main.py`、`EmoLabel.py`），程式碼保留在 git 歷史中。
