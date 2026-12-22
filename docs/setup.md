[回到 README](../README.md)

# 安裝、設定與登入

## 快速開始

需要 Docker 和 Docker Compose。

```bash
git clone https://github.com/NatLee/simply-nlp-classification-labeling-platform.git
cd simply-nlp-classification-labeling-platform
docker compose up -d --build
```

打開 <http://localhost:5000>（和舊版同一個 port；要換的話設 `LABEL_PORT`，例如 `LABEL_PORT=8080 docker compose up -d`）：

1. 第一次進入會請你選一位標注者，輸入名字新增就好。
2. 按「新增專案」，選一個範本。
3. 到「匯入匯出」上傳資料。不知道格式的話，那一頁可以下載這個專案的 CSV 範本和幾個範例檔。
4. 到「標注」開始標。按 `?` 可以看所有快捷鍵。

資料存在 Docker volume `labeling-data`（SQLite 資料庫和上傳的圖片、音訊），備份這個 volume 就好。

## 設定

都用環境變數設定，全部有預設值。用 Compose 時寫在同一個資料夾的 `.env`（已經被 `.gitignore` 和 `.dockerignore` 排除）。

| 變數 | 預設 | 說明 |
|---|---|---|
| `LABEL_BIND` | `0.0.0.0:5000` | 監聽位址 |
| `LABEL_DATA_DIR` | `data`（Docker 內是 `/app/data`） | 資料庫和媒體檔的資料夾 |
| `LABEL_DATABASE_PATH` | `$LABEL_DATA_DIR/labels.db` | SQLite 檔案 |
| `LABEL_STATIC_DIR` | `src/web/dist`（Docker 內是 `/app/web`） | 前端檔案 |
| `LABEL_MAX_UPLOAD_MB` | `200` | 上傳檔案的大小上限；zip 解開後最多是這個的 5 倍 |
| `LABEL_PORT` | `5000` | 只有 Compose 用：對外的 port |
| `LLM_PROVIDER` | （空） | `anthropic` 或 `openai`；空的時候 AI 功能關閉 |
| `ANTHROPIC_API_KEY` | （空） | Claude API 的 key |
| `ANTHROPIC_MODEL` | `claude-opus-5-5` | Claude 模型 |
| `ANTHROPIC_EFFORT` | `low` | 思考深度（`low`、`medium`、`high`…）；`off` 表示不送（給不支援的舊模型） |
| `ANTHROPIC_FALLBACKS` | `default` | 模型拒答時讓 API 改用建議的備用模型重跑；`off` 關閉 |
| `ANTHROPIC_BASE_URL` | `https://api.anthropic.com` | 走代理時才需要改 |
| `OPENAI_BASE_URL` | `https://api.openai.com/v1` | OpenAI 相容服務的網址，例如 Ollama 是 `http://主機:11434/v1` |
| `OPENAI_API_KEY` | （空） | 需要的話才填（Ollama 不用） |
| `OPENAI_MODEL` | （空，必填） | 模型名稱 |
| `LLM_TIMEOUT_SECS` | `120` | 每個請求的逾時 |
| `LLM_CONCURRENCY` | `2` | 批次預標同時送幾個請求 |
| `ADMIN_PASSWORD` | （空） | 設了才會啟用內建登入，見下方「登入」；至少 8 個字元 |
| `ADMIN_USERNAME` | `admin` | 管理員帳號 |
| `PUBLIC_URL` | （空） | 外部看到的網址，例如 `https://label.example.com`；檢查請求來源用，是 https 時 session cookie 會加 Secure |
| `COOKIE_SECURE` | 看 `PUBLIC_URL` | `true`／`false`：強制設定 session cookie 的 Secure |
| `RUST_LOG` | `info,sqlx=warn` | 伺服器 log 等級 |

## 登入

預設不用登入（和舊版一樣），選誰就以誰的身分標注，適合放在自己的電腦或信任的內網。要讓別人從網路連進來，請打開內建登入，並放在 HTTPS 後面（例如 Caddy、nginx 或 Cloudflare Tunnel），不然任何人都能看資料、用你的 AI 額度。

在 `.env` 加上管理員密碼，重新啟動就會啟用：

```dotenv
ADMIN_PASSWORD=請換成一個長的密碼
# ADMIN_USERNAME=admin                     # 預設值
PUBLIC_URL=https://label.example.com       # 經過 HTTPS 時設定，cookie 會加上 Secure
```

- 每次啟動都會確認管理員帳號：沒有就建立，已經有了就把密碼改成 `ADMIN_PASSWORD`。忘記密碼時，改這個值再重新啟動就好。沒有任何預設密碼。
- 管理員到「帳號管理」新增帳號、改角色、重設密碼、停用帳號。停用或重設密碼後，那個人已經登入的裝置會被登出。
- 角色：**標注者**可以看資料、標注、要 AI 建議；**審核者**再加上匯出、隱藏資料和批次預標；**管理員**全部都可以，包括專案設定、匯入和帳號管理。
- 每個帳號就是一位標注者，登入後只能用自己的身分標注。建立帳號時會連到同名的標注者，所以啟用登入前用這個名字標的資料，會歸到這個帳號。
- 啟用之後，除了 `/api/health`、`/api/meta` 和登入本身，所有 API 都要登入，包括 AI 建議、匯入匯出、圖片和音訊檔。用命令列呼叫時要先登入、帶上 cookie：

  ```bash
  curl -c jar -H 'Content-Type: application/json' -d '{"username":"admin","password":"…"}' http://localhost:5000/api/auth/login
  curl -b jar http://localhost:5000/api/projects
  ```

- 密碼用 argon2 雜湊保存；session 放在 HttpOnly、SameSite=Lax 的 cookie，30 天後過期，資料庫只存 token 的雜湊。寫入的請求如果來自別的網站（`Origin` 和這個網站不同）會被拒絕。同一個帳號 15 分鐘內登入失敗 5 次，會暫時擋下。
