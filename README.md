# 同花顺金融数据 Rust SDK

本项目是社区维护的 Rust 客户端库，用于调用[同花顺金融数据 API](https://fuyao.aicubes.cn/docs/)。它不是官方 SDK；接口能力、数据范围、访问权限和 API Key 均以官方服务文档为准。

客户端默认连接 `https://fuyao.aicubes.cn`，自动携带 `X-api-key` 请求头，并将服务端统一的 `ApiResponse` 响应转换为 Rust 类型和错误。

## 安装

推荐使用 `cargo add` 添加依赖：

```bash
cargo add hi_think_financial
cargo add tokio --features macros,rt-multi-thread
```

添加后 `Cargo.toml` 中会包含类似配置：

```toml
[dependencies]
hi_think_financial = "0.1.6"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## API Key

先从[快速开始文档](https://fuyao.aicubes.cn/docs/quickstart/)获取 API Key，然后在本地环境变量中配置：

```powershell
$env:FUYAO_API_KEY = "你的 API Key"
```

Linux/macOS:

```bash
export FUYAO_API_KEY="你的 API Key"
```

## 快速开始

下面是一个完整的可运行示例，用关键词搜索标的并打印匹配结果：

```rust
use hi_think_financial::{HiThinkFinancialClient, types};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("FUYAO_API_KEY")?;
    let client = HiThinkFinancialClient::new(&api_key);

    let result = client
        .ticker_search(types::TickerSearchRequest {
            q: "贵州茅台".to_string(),
            asset_type: Some(types::TickerAssetType::AShare),
            limit: Some(10),
        })
        .await?;

    for item in result.item {
        println!("{} {} {}", item.thscode, item.ticker, item.name);
    }

    Ok(())
}
```

运行：

```bash
cargo run
```

## 使用方式

这个 crate 的核心用法是：

1. 用 `HiThinkFinancialClient::new(api_key)` 创建客户端。
2. 从 `hi_think_financial::types` 中选择对应的请求结构体和枚举。
3. 调用客户端上的异步方法，例如 `ticker_search`、`a_share_prices_snapshot`、`income_statements`。
4. 使用 `.await?` 取得强类型响应。

所有接口方法都会返回 `anyhow::Result<T>`。HTTP 请求失败、HTTP 状态码非 2xx、接口业务 `code != 0` 或成功响应缺少 `data` 时都会返回错误。

## 常用案例

### 按市场或资产类别查标的

这两个接口共用 `TickerAssetType`。请求用 `asset_type` 筛选，响应的 `data.item[].asset_type` 表示每条标的所属的类别。

- 标的检索 `GET /api/meta/tickers/search` · [官方文档](https://fuyao.aicubes.cn/docs/api-reference/ticker-search/)
- 标的列表 `GET /api/meta/tickers/list` · [官方文档](https://fuyao.aicubes.cn/docs/api-reference/ticker-list/)

用 `ticker_search_with_filters` 按交易所和多个资产类别筛选，用 `ticker_list_with_filters` 分页获取多个资产类别的代码表。例如查询 ETF 和 LOF 时，可传 `asset_types: vec![types::TickerAssetType::FundEtf, types::TickerAssetType::FundLof]`。列表省略资产筛选时返回全部类别，只需要 A 股时请显式指定 `AShare`。查询结果包含可空的上市日期、到期日、最后交易日和最后交割日。

### 查询 A 股交易日历

`trading_days()` 查询以上海时区今日为终点的过去一年交易日。指定区间时调用 `trading_days_in_range`，传入 `types::TradingDaysRangeRequest { start_date: "20260501".into(), end_date: "20260531".into() }`。起止日期均包含在查询区间内，单次最多十个自然年。

### 查询 A 股实时快照

```rust
use hi_think_financial::{HiThinkFinancialClient, types};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HiThinkFinancialClient::new(&std::env::var("FUYAO_API_KEY")?);

    let snapshot = client
        .a_share_prices_snapshot(types::ASharePricesSnapshotRequest {
            thscodes: Some("600519.SH,000001.SZ".to_string()),
            limit: None,
            offset: None,
        })
        .await?;

    for item in snapshot.item {
        println!(
            "{} 最新价: {}, 涨跌幅: {}%",
            item.thscode, item.last_price, item.price_change_ratio_pct
        );
    }

    Ok(())
}
```

### 查询历史日 K

时间参数使用 Unix 毫秒时间戳。

```rust
use hi_think_financial::{HiThinkFinancialClient, types};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HiThinkFinancialClient::new(&std::env::var("FUYAO_API_KEY")?);

    let bars = client
        .a_share_prices_historical(types::ASharePricesHistoricalRequest {
            thscode: "600519.SH".to_string(),
            interval: types::PriceInterval::Day1,
            start: 1_716_105_600_000,
            end: 1_747_648_000_000,
            adjust: Some(types::PriceAdjust::Forward),
            offset: None,
        })
        .await?;

    for bar in bars.item.iter().take(5) {
        println!("{} close={}", bar.date_ms, bar.close_price);
    }

    Ok(())
}
```

### 查询财务报表

```rust
use hi_think_financial::{HiThinkFinancialClient, types};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HiThinkFinancialClient::new(&std::env::var("FUYAO_API_KEY")?);

    let income = client
        .income_statements(types::FinancialStatementsRequest {
            thscode: "600519.SH".to_string(),
            period: types::FinancialPeriod::Annual,
            limit: Some(4),
            start: None,
            end: None,
        })
        .await?;

    for report in income.item {
        println!(
            "{} {} revenue={:?} net_profit={:?}",
            report.metadata.fiscal_year,
            report.metadata.fiscal_period,
            report.operating_income,
            report.net_profit
        );
    }

    Ok(())
}
```

### 查询指数列表与成分股

```rust
use hi_think_financial::{HiThinkFinancialClient, types};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HiThinkFinancialClient::new(&std::env::var("FUYAO_API_KEY")?);

    let indexes = client
        .ths_index_list(types::ThsIndexListRequest {
            tag: Some(types::ThsIndexTag::Industry),
        })
        .await?;

    if let Some(index) = indexes.item.first() {
        let constituents = client
            .ths_index_constituents(types::ThsIndexConstituentsRequest {
                thscode: index.thscode.clone(),
            })
            .await?;

        println!("{} 成分股数量: {}", index.name, constituents.item.len());
    }

    Ok(())
}
```

### 获取全市场 Parquet 下载链接

```rust
use hi_think_financial::HiThinkFinancialClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HiThinkFinancialClient::new(&std::env::var("FUYAO_API_KEY")?);

    let dump = client.market_dump_daily_k_download_url().await?;
    println!("download: {}", dump.presigned_url);
    println!("expires in: {} seconds", dump.expires_in_seconds);

    Ok(())
}
```

### 查询特殊数据

```rust
use hi_think_financial::{HiThinkFinancialClient, types};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HiThinkFinancialClient::new(&std::env::var("FUYAO_API_KEY")?);

    let hot = client
        .hot_stock_list(types::HotRankingRequest {
            period: Some(types::RankingPeriod::Day),
        })
        .await?;

    for item in hot.item.iter().take(10) {
        println!("#{} {} {}", item.rank, item.thscode, item.name);
    }

    let dragon_tiger = client
        .dragon_tiger_list(types::DragonTigerListRequest {
            board_type: Some(types::DragonTigerBoardType::All),
            date: None,
        })
        .await?;

    println!(
        "{} 龙虎榜股票数: {}",
        dragon_tiger.trade_date, dragon_tiger.stock_count
    );

    Ok(())
}
```

## 参数约定

- `thscode` 使用带交易所后缀的同花顺代码，例如 `600519.SH`、`000001.SZ`。
- 多标的接口使用英文逗号拼接，例如 `600519.SH,000001.SZ`。
- 时间区间参数通常使用 Unix 毫秒时间戳，日期格式以各端点为准。交易日历使用 `yyyyMMdd`。
- 请求结构体中的 `Option` 字段传 `None` 时会省略该查询参数，由服务端使用默认值。

## 提供的接口

历史 K 线和财报各有原生批量方法。每次在 `thscodes` 中传入最多 10 个完整代码，以英文逗号分隔。服务端按去重前的数量校验，响应按有效标的分组。有资格查询但无数据的标的仍会返回，组内 `timestamp` 为 `null`，`item` 为空列表。

| 批量数据 | SDK 方法 | 官方文档 |
| --- | --- | --- |
| A 股历史日线、周线、月线 | `a_share_prices_historical_batch` | [A 股历史 K 线](https://fuyao.aicubes.cn/docs/api-reference/prices/#historical-batch) |
| 指数历史日线 | `index_prices_historical_batch` | [指数历史 K 线](https://fuyao.aicubes.cn/docs/api-reference/a-share-index/#historical-batch) |
| ETF 前复权历史日线 | `fund_market_historical_batch` | [ETF 历史日线](https://fuyao.aicubes.cn/docs/api-reference/fund-market/#historical-batch) |
| A 股利润表 | `income_statements_batch` | [批量利润表](https://fuyao.aicubes.cn/docs/api-reference/financials/#income-statements-batch) |
| A 股资产负债表 | `balance_sheets_batch` | [批量资产负债表](https://fuyao.aicubes.cn/docs/api-reference/financials/#balance-sheets-batch) |
| A 股现金流量表 | `cash_flow_statements_batch` | [批量现金流量表](https://fuyao.aicubes.cn/docs/api-reference/financials/#cash-flow-statements-batch) |

- 标的检索与代码表
- 基金资料、重仓股、净值、收益与持有人结构
- 场内 ETF/LOF 行情快照，通过 `fund_market_snapshot` 的 `thscode` 参数一次查询最多 100 个证券代码
- ETF 前复权历史日 K 线，通过 `fund_market_historical` 查询单只 ETF，响应的 `adjust` 字段为 `null`
- A 股行情快照、历史 K 线与估值快照（`a_share_valuations_snapshot`）
- 全市场日 K、近十日 K 线与复权因子数据导出
- 除复权因子
- 利润表、资产负债表、现金流量表与财务指标
- A 股交易日历
- 同花顺指数列表、指数成分股、指数行情快照与历史 K 线
- 涨停池与连板梯队
- 热度飙升榜、热股榜、历史热股榜与热榜排名走势
- 个股异动原因列表与批量查询
- 龙虎榜

## 开发

贡献代码前，准备好 Python 3、pre-commit 和 Go，然后在仓库根目录安装 Git hooks。

```bash
go install github.com/conventionalcommit/commitlint@v0.10.1
pre-commit install
```

将 `commitlint` 的安装目录加入 `PATH`，默认是 `$(go env GOPATH)/bin`。`pre-commit` hook 会阻止直接向 `master` 或 `main` 提交，`commit-msg` hook 会检查提交信息，例如 `fix: handle rate limits`。

## 文档

- [官方文档](https://fuyao.aicubes.cn/docs/)
- [快速开始与 API Key](https://fuyao.aicubes.cn/docs/quickstart/)
- [REST API 参考](https://fuyao.aicubes.cn/docs/api-reference/overview/)

## 联系我

- [Bilibili](https://space.bilibili.com/3546892086544493)

## 扫码加群

![同花顺金融数据社区群二维码](docs/image/hi_think_financial_community.png)
