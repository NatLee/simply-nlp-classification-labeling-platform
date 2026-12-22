[回到 README](../README.md)

# AI 輔助標注

沒有設定時這個功能是關的，其他功能照常。要打開的話，在 `docker-compose.yml` 旁邊建立 `.env`，二選一：

```dotenv
# Claude API
LLM_PROVIDER=anthropic
ANTHROPIC_API_KEY=sk-ant-...
# ANTHROPIC_MODEL=claude-opus-5-5   # 預設值
```

```dotenv
# OpenAI 相容服務：OpenAI、Ollama、vLLM、LM Studio…
LLM_PROVIDER=openai
OPENAI_BASE_URL=http://host.docker.internal:11434/v1   # 例如本機的 Ollama
OPENAI_MODEL=qwen3-vl:2b-instruct
# OPENAI_API_KEY=...                                   # OpenAI 等需要 key 的服務才填
```

改完執行 `docker compose up -d` 重新啟動，左下角會顯示「AI 輔助已開啟」和模型名稱。API key 只在伺服器的環境變數裡，不會寫進資料庫，也不會傳到瀏覽器。

用 Ollama 在自己的電腦跑模型，資料就不會離開這台機器：

```bash
docker run -d --name ollama -p 11434:11434 -v ollama:/root/.ollama ollama/ollama
docker exec ollama ollama pull qwen3-vl:2b-instruct
```

這條路實際用 Docker 的 Ollama 0.40.5 跑過：`qwen3-vl:2b-instruct`（1.9 GB，看得懂圖）每筆圖片約 10 秒（含第一次載入）、文字 1–2 秒，建議和理由都正常存回平台，按 A 接受後標注的來源記成「看過 AI 建議後送出」。兩件要注意的事：

- **推理（thinking）版本的模型會把上下文用完。** `qwen3-vl:2b` 的思考也佔上下文，Ollama 預設只有 4096 個 token，圖片那筆生成到一半被截斷。換成不思考的 `-instruct` 版，或啟動 Ollama 時加 `-e OLLAMA_CONTEXT_LENGTH=8192`，兩種都試過可以解決。
- **小模型的自評信心不準。** 2B 的模型幾乎每筆都說自己有 90–100% 的把握，類型也常選錯（「明天要搬家」選了「通用指令」）。自動接受的門檻請搭配人工抽查使用。

Claude API 這條路的請求格式、回應解析、重試和錯誤處理都用本機的假伺服器測過（`src/api/tests/api.rs`），但這台開發機沒有 Claude 的 API key，**沒有對真的 Claude API 跑過**。


## 送什麼給模型、拿回什麼

- **送出**：專案設定裡的標注說明、每個欄位的名稱、說明、選項和範圍，以及這筆資料的文字和圖片。圖片的長邊超過 1568 px 會先縮小，不支援的格式（例如 BMP）轉成 PNG。音訊不會送出（Claude 不收音訊），只送文字。
- **拿回**：每個欄位的值、模型自評的信心（0 到 1）、一兩句繁體中文的理由。平台要求模型照 JSON Schema 回答（Claude 用 `output_config.format`，OpenAI 相容服務用 `response_format` 的 `json_schema`）。不支援結構化輸出的小模型也會照提示回 JSON，前後多寫的文字會被略過。
- **再檢查一次**：分數超出範圍就夾回範圍、對齊到格子，不認得的選項丟掉，沒辦法用的欄位留空，不會存進不合法的值。
- **信心是模型自己估的，不一定準**。自動接受的門檻預設關閉，要在「專案設定」打開；打開之前，建議先在統計頁看「AI · 模型」和人的 Cohen's kappa。
- 請求遇到 429、5xx（含 Claude 的 529 overloaded）或連線錯誤時，會重試兩次；還是失敗就在畫面上顯示原因（例如「API key 無效」「找不到模型」）。

## Claude API 的細節

Rust 沒有官方的 Anthropic SDK，所以直接呼叫 Messages API（`POST /v1/messages`，`anthropic-version: 2026-10-21`）：

- 預設模型 `claude-opus-5-5`，思考深度 `effort: low`（分類是短任務，`ANTHROPIC_EFFORT` 可以改）。Opus 5.5 的思考一定開著，不另外設定。
- 預設開啟伺服器端的備用模型（`fallbacks: "default"`，beta 標頭 `server-side-fallback-2026-07-01`）：模型拒答時，API 會自動改用 Anthropic 建議的備用模型重跑一次，建議面板上會顯示實際回答的模型。不想要的話設 `ANTHROPIC_FALLBACKS=off`。
- 不送 `temperature`、`top_p`、`top_k`（這個 API 版本不接受）。
- 圖片用 base64 的 `image` 區塊，放在文字前面。
