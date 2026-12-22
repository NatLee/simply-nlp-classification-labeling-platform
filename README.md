<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/NatLee/simply-nlp-classification-labeling-platform/main/docs/images/hero-dark.png">
    <img src="https://raw.githubusercontent.com/NatLee/simply-nlp-classification-labeling-platform/main/docs/images/hero-light.png" alt="Simply Label 分類標注平台：匯入 CSV、JSONL 或 zip，AI（Claude API 或 OpenAI 相容服務）先給分數、類別、信心和理由，人用鍵盤接受或修改，最後匯出 CSV、JSONL 和微調用的聊天格式">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/NatLee/simply-nlp-classification-labeling-platform/actions/workflows/ci.yml"><img src="https://github.com/NatLee/simply-nlp-classification-labeling-platform/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/Rust-axum%20%2B%20SQLite-b7410e" alt="Rust：axum＋SQLite">
  <img src="https://img.shields.io/badge/React-Tailwind%20CSS-0d9488" alt="React＋Tailwind CSS">
  <img src="https://img.shields.io/badge/Docker-one%20image-2496ed" alt="Docker：一個映像檔">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License: MIT"></a>
</p>

自架的分類標注平台：替文字、圖片或「文字加圖片」標上分數和類別，做成訓練或評估模型用的資料集。要標哪些欄位，每個專案自己定；可以多人一起標，平台會算大家的一致性。

接上 Claude API 或任何 OpenAI 相容的服務（OpenAI、Ollama、vLLM、LM Studio）之後，模型會先給建議和理由，人按一個鍵接受或修改。不接也能用。

*A self-hosted labeling platform for scores and categories on text, images or both, with multi-annotator agreement stats and optional AI pre-labelling through the Claude API or any OpenAI-compatible endpoint. Rust + React, one Docker image. The UI is in Traditional Chinese.*

## 功能

| 功能 | 做什麼 |
|---|---|
| **自訂標注結構** | 分數滑桿、單選、多選、自由標籤、文字說明，標到一半也能改 |
| **文字、圖片、音訊** | 圖片可以點開放大，音訊直接播放 |
| **鍵盤就能標** | 選選項、送出、換下一筆都有快捷鍵；被標越少次的越先出現 |
| **AI 輔助標注** | 建議值、自評信心和一句理由；也能批次預標，信心不夠的留給人確認 |
| **多人和一致性** | Cohen's／Fleiss' kappa、Krippendorff's alpha，也看得到 AI 和人一不一致 |
| **匯入** | CSV、JSONL、zip，有一列不對就整批不匯入，並列出問題 |
| **匯出** | CSV、JSONL、zip，還有微調和評估用的聊天格式 |
| **登入** | 選用，分標注者、審核者、管理員 |

2019 年的 Flask 版（emoLabel）功能全部保留，舊的 `emoLabel.db` 和 CSV 範本都能[直接匯入](docs/data.md#從舊版flask-版升級)。

## 畫面

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/screenshot-label.png"><img src="docs/images/gallery/label.webp" alt="標注頁：中間是要標的句子和表單（評分滑桿、情緒、類型、自訂標籤），右邊是 AI 建議面板，顯示模型自評信心 98%、理由和每個欄位的建議值" width="100%"></a>
      <br><b>標注</b><br>中間是句子和表單，右邊是 AI 的建議和理由
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/screenshot-label-dark.png"><img src="docs/images/gallery/label-dark.webp" alt="深色模式的圖文標注：上面是一張貓的圖和「我家的貓今天又打翻水杯」，下面是圖文相符、主題、標籤三個欄位，右邊是 AI 的建議" width="100%"></a>
      <br><b>圖文標注</b><br>一筆資料可以是圖片加文字；這是深色模式
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/screenshot-stats.png"><img src="docs/images/gallery/stats.webp" alt="進度與一致性：覆蓋率、每位標注者的筆數、標注來源、各欄位的分布、alpha 和 kappa" width="100%"></a>
      <br><b>進度與一致性</b><br>誰標了多少、大家標得一不一樣
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/screenshot-accounts.png"><img src="docs/images/gallery/accounts.webp" alt="帳號管理（啟用內建登入時）：新增帳號、改角色（標注者、審核者、管理員）、重設密碼、停用" width="100%"></a>
      <br><b>帳號管理</b><br>啟用內建登入後，在這裡管理角色和密碼
    </td>
  </tr>
</table>

畫面裡的資料是 `examples/` 的範例，AI 建議來自本機 Ollama 上的 `qwen3-vl:2b-instruct` 和 `qwen3-vl:2b`。

## 快速開始

需要 Docker 和 Docker Compose。

```bash
git clone https://github.com/NatLee/simply-nlp-classification-labeling-platform.git
cd simply-nlp-classification-labeling-platform
docker compose up -d --build
```

打開 <http://localhost:5000>，輸入名字、選一個範本新增專案，到「匯入匯出」上傳資料（那一頁有範例檔可以下載），就能開始標注。按 `?` 可以看所有快捷鍵。

想要 AI 建議的話，在 `.env` 填上[模型服務的設定](docs/ai.md)。

> [!WARNING]
> 預設不用登入，適合自己的電腦或信任的內網。要讓別人從網路連進來，請先[打開內建登入](docs/setup.md#登入)並放在 HTTPS 後面，不然任何人都能看資料、用你的 AI 額度。

## 文件

| 文件 | 內容 |
|---|---|
| [標注與統計](docs/usage.md) | 完整功能、標注流程圖、鍵盤快捷鍵、一致性怎麼算 |
| [匯入與匯出](docs/data.md) | 欄位和檔案格式、共識規則、從 Flask 版升級 |
| [AI 輔助標注](docs/ai.md) | 接 Claude API 或 Ollama、送什麼給模型、實測過什麼 |
| [安裝、設定與登入](docs/setup.md) | 第一次使用、環境變數、帳號和角色 |
| [HTTP API](docs/api.md) | 所有端點 |
| [開發](docs/development.md) | 架構圖、專案結構、測試、版本紀錄，以及[踩坑紀錄](docs/pitfalls.md) |

## 授權和範例資料

- `examples/` 的句子是為這個 repo 寫的，圖片是用 ImageMagick 畫的示意圖，可以自由使用。
- 舊版的測試資料來自 [sweslo17/chinese_sentiment](https://github.com/sweslo17/chinese_sentiment)。那個 repo 沒有授權條款，所以這裡不附它的資料，舊介面上引用的三句也拿掉了。
- 這個專案用 [MIT 授權](LICENSE)。

## 貢獻者

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tbody>
    <tr>
      <td align="center"><a href="https://github.com/NatLee"><img src="https://avatars.githubusercontent.com/u/10178964?v=3?s=100" width="100px;" alt="Nat Lee"/><br /><sub><b>Nat Lee</b></sub></a></td>
      <td align="center"><a href="https://github.com/h-alice"><img src="https://avatars.githubusercontent.com/u/16372174?v=3?s=100" width="100px;" alt="H-Alice"/><br /><sub><b>H-Alice</b></sub></a></td>
    </tr>
  </tbody>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->
