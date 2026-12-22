[回到 README](../README.md)

# 匯入與匯出

## 匯入

上傳到「匯入匯出」頁，或用 API：

```bash
# 建立一個舊版相容的專案，匯入含標注的舊範本，再匯出共識
curl -s -H 'Content-Type: application/json' -d '{"name":"example","templateId":"legacy-emotion"}' http://localhost:5000/api/projects
curl -s -F file=@examples/labelDataExample.csv http://localhost:5000/api/projects/1/import
curl -s "http://localhost:5000/api/projects/1/export?format=csv&mode=items"
```

```
{"format":"csv","rows":4,"created":4,"duplicates":0,"annotations":4,"media":0}
item_id,text,media,n_annotations,score,tag,type,tag_opt
1,今天的晚餐超好吃，下次還要再來！,,1,5.0,happy,,"[""美食""]"
…
```

欄位（CSV 的欄名或 JSONL 的鍵）：

| 欄位 | 意思 |
|---|---|
| `text` | 文字（舊範本的 `Text` 也可以） |
| `image`、`audio`、`media`、`file_name` | 媒體檔：zip 裡的相對路徑，或 `data:image/png;base64,…`。不收網址 |
| 和標注欄位 id 一樣的欄位 | 這一列已經標好的值。多選和標籤寫成 JSON 陣列，例如 `["美食","交通"]` |
| `annotator` | 這一列標注的標注者名字；沒有就是不具名的標注 |
| `hidden` | `true` 時不出現在標注佇列 |
| 其他欄位 | 存進這筆資料的 `meta`，匯出時原樣帶出 |

- **JSONL**：一行一個物件，鍵同上；也可以用 `"annotations": [{"annotator": "Amy", "values": {...}}]` 一次放多筆標注。整個檔案是 JSON 陣列也可以。
- **zip**：放圖片或音訊（png、jpg、gif、webp、bmp、mp3、wav、ogg、m4a、flac、webm）。有 `items.jsonl`、`metadata.jsonl` 或 `items.csv` 時當成清單，路徑相對於清單檔；沒有清單時一個媒體檔一筆，同名的 `.txt`（例如 `cat.jpg` 配 `cat.txt`）當作文字。
- 同一個專案裡，文字和媒體都一樣的資料只會留一筆；同一次匯入裡重複的列（例如每位標注者一列）會合併到同一筆。
- 檔案要是 UTF-8。用 Excel 的話，另存成「CSV UTF-8」。

範例檔在 [`examples/`](../examples/)，句子是為這個 repo 寫的，圖片是用 [`make-image-sample.sh`](../examples/make-image-sample.sh) 畫的，可以自由使用。

## 匯出

| 格式 | 內容 | 適合 |
|---|---|---|
| CSV（每筆標注一列） | 資料、標注者、來源、時間、每個欄位的值。開頭有 BOM，Excel 開中文不會亂碼 | 人工檢查、交給別的工具 |
| CSV（每筆資料一列） | 每筆的過半數共識和標注數 | 直接訓練分類器 |
| JSONL | 每筆一行：內容、媒體資訊、`meta`、所有標注、共識。可以再匯入 | 程式處理、備份 |
| zip | `items.jsonl`＋`media/` 裡的圖片和音訊。可以再匯入 | 搬到另一台機器 |
| 聊天格式 JSONL | `messages`：system 是標注說明和欄位、user 是資料（圖片用 data URL）、assistant 是共識標注的 JSON | 微調（OpenAI、TRL、LLaMA-Factory 都讀這個格式）、評估模型 |

共識的規則是過半數：分數取平均後對齊到最近的一格；單選要超過一半的人選同一個，否則不給；多選和標籤取超過一半的人選的項目；文字說明取最新的一筆。做評估資料時可以勾「共識不算高信心自動接受的 AI 標注」，避免拿模型自己的答案評模型。

聊天格式用的提示和 AI 輔助標注是同一套，所以拿它微調出來的模型，接回這個平台當 OpenAI 相容服務時，看到的提示和訓練時一樣。

## 從舊版（Flask 版）升級

舊的 `emoLabel.db` 有兩種匯入方式，都會建立一個新專案，舊檔只會被讀取、不會被改動：

- **網頁**：在「所有專案」按「匯入舊版 emoLabel.db」。
- **指令**：

  ```bash
  docker compose cp emoLabel.db labeling:/app/data/emoLabel.db
  docker compose exec labeling simply-nlp-labeling import-legacy /app/data/emoLabel.db --name 舊資料 --utc-offset +08:00
  ```

  ```
  已匯入成專案 #2「舊資料」：4 筆文字（其中 1 筆隱藏）、4 筆標注，1 筆找不到對應文字的標注已略過
  ```

舊版的資料怎麼對應過來：

| 舊版 | 新版 |
|---|---|
| `emotion.text` | 一筆資料的文字。純數字的文字在舊資料庫裡是整數，會轉回字串 |
| `emotion.flag = 0` | 隱藏的資料：留著，但不會出現在標注佇列 |
| `label.score`、`tag`、`type`、`tag_opt` | 同名的四個欄位。`tag_opt` 原本是 Python 的清單字串（`['政治']`），會轉成標籤陣列 |
| 一筆文字被標很多次 | 每次都是一筆「沒有標注者身分」的標注，一致性統計（Fleiss' kappa）照樣能算 |
| `date`、`updateDate`（沒有時區） | 用你指定的時區換算（網頁匯入時用瀏覽器的時區）；原始字串也存在資料的 `meta` 裡 |

舊版的兩種 CSV 範本也照樣能用：只有 `Text` 一欄的檔案一行就是一筆（文字裡的逗號會保留，和舊版一樣）；`Level,Classes,Custom classes,Text` 的檔案會連同標注一起匯入（舊版的這個功能只寫到一半，從來沒有開放過）。
