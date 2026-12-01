use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 同花顺金融数据 API 的统一响应信封。
#[derive(Deserialize, Debug)]
#[serde(bound(deserialize = "T: DeserializeOwned"))]
pub struct ApiResponse<T: DeserializeOwned> {
	/// 业务状态码；`0` 表示请求成功。
	pub code: i64,
	/// 状态码对应的描述信息。
	pub message: String,
	/// 请求的唯一标识，可用于定位服务端日志。
	pub request_id: String,
	/// 接口实际返回的数据。
	pub data: Option<T>,
}

/// 标的元数据接口共用的资产类别。
///
/// - 标的检索 `GET /api/meta/tickers/search`。见[官方文档](https://fuyao.aicubes.cn/docs/api-reference/ticker-search/)。
/// - 标的列表 `GET /api/meta/tickers/list`。见[官方文档](https://fuyao.aicubes.cn/docs/api-reference/ticker-list/)。
///
/// 请求用 `asset_type` 筛选资产类别，响应的 `data.item[].asset_type` 表示该标的所属的单一类别。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TickerAssetType {
	/// A 股。
	AShare,
	/// A 股指数。
	AShareIndex,
	/// 场外公募基金。
	FundOtc,
	/// ETF 基金。
	FundEtf,
	/// LOF 基金。
	FundLof,
	/// 公募 REITs。
	FundReits,
	/// 外汇。
	Forex,
	/// 期货。
	Futures,
	/// 期货商品指数合约。
	FuturesCommodityIndex,
	/// 期权。
	Options,
}

impl TickerAssetType {
	fn as_str(self) -> &'static str {
		match self {
			Self::AShare => "a-share",
			Self::AShareIndex => "a-share-index",
			Self::FundOtc => "fund-otc",
			Self::FundEtf => "fund-etf",
			Self::FundLof => "fund-lof",
			Self::FundReits => "fund-reits",
			Self::Forex => "forex",
			Self::Futures => "futures",
			Self::FuturesCommodityIndex => "futures-commodity-index",
			Self::Options => "options",
		}
	}
}

fn serialize_ticker_asset_types<S: serde::Serializer>(
	types: &[TickerAssetType],
	serializer: S,
) -> Result<S::Ok, S::Error> {
	let names: Vec<_> = types.iter().map(|asset_type| asset_type.as_str()).collect();
	serializer.serialize_str(&names.join(","))
}

/// 标的检索请求参数。
///
/// 接口地址：`GET /api/meta/tickers/search`。
///
/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/ticker-search/)。
#[derive(Debug, Serialize)]
pub struct TickerSearchRequest {
	/// 搜索关键词，支持完整 thscode、ticker 代码或中英文名称的子串匹配。
	pub q: String,
	/// 可选的资产类别过滤条件。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub asset_type: Option<TickerAssetType>,
	/// 可选的返回条数上限；服务端默认值为 10，最大值为 50。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u8>,
}

impl TickerSearchRequest {
	/// 使用必填的搜索关键词创建请求，保留服务端的可选参数默认值。
	pub fn new(q: impl Into<String>) -> Self {
		Self { q: q.into(), asset_type: None, limit: None }
	}
}

/// 标的检索请求，支持交易所和多个资产类别筛选。
#[derive(Debug, Serialize)]
pub struct TickerSearchQuery {
	/// 搜索关键词，支持完整 thscode、ticker 代码或中英文名称的子串匹配。
	pub q: String,
	/// 可选的交易所代码，例如 `SH`、`CFFEX` 或 `SZSE`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub exchange: Option<String>,
	/// 资产类别过滤条件。空列表省略该参数。
	#[serde(
		rename = "asset_type",
		skip_serializing_if = "Vec::is_empty",
		serialize_with = "serialize_ticker_asset_types"
	)]
	pub asset_types: Vec<TickerAssetType>,
	/// 可选的返回条数上限，服务端默认值为 10，最大值为 50。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u8>,
}

/// 标的检索接口的响应数据。
///
/// 接口地址：`GET /api/meta/tickers/search`。
///
/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/ticker-search/)。
#[derive(Debug, Deserialize)]
pub struct TickerSearchResponse {
	/// 当前代码表快照的上游加载时间，单位为毫秒。
	pub timestamp: i64,
	/// 匹配到的标的列表。
	pub item: Vec<TickerSearchItem>,
}

/// 标的检索结果中的单个标的。
#[derive(Debug, Deserialize)]
pub struct TickerSearchItem {
	/// 完整的同花顺代码，例如 `600519.SH`。
	pub thscode: String,
	/// 不含交易所后缀的证券代码，例如 `600519`。
	pub ticker: String,
	/// 标的展示名称。
	pub name: String,
	/// 交易所后缀。场外基金和无后缀的指数可返回 `null`。
	pub exchange: Option<String>,
	/// 对外资产类别。
	pub asset_type: TickerAssetType,
	/// 币种代码，A 股当前固定为 `CNY`。
	pub currency: String,
	/// 上市日期，格式为 `yyyy-MM-dd`。
	pub list_date: Option<String>,
	/// 合约到期日，格式为 `yyyy-MM-dd`。
	pub end_date: Option<String>,
	/// 最后交易日，格式为 `yyyy-MM-dd`。
	pub last_trade_date: Option<String>,
	/// 最后交割日，格式为 `yyyy-MM-dd`。
	pub last_delivery_date: Option<String>,
}

/// 标的列表获取接口的请求参数。
///
/// 接口地址：`GET /api/meta/tickers/list`。
#[derive(Debug, Serialize)]
pub struct TickerListRequest {
	/// 可选的资产类别。省略时服务端返回全部类型。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub asset_type: Option<TickerAssetType>,
	/// 可选的单页返回条数；服务端默认值为 1000，最大为 10000。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u16>,
	/// 可选的分页偏移量；服务端默认值为 0。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<u64>,
}

/// 标的列表请求，支持同时按多个资产类别筛选。
#[derive(Debug, Default, Serialize)]
pub struct TickerListQuery {
	/// 资产类别过滤条件。空列表由服务端返回全部类型。
	#[serde(
		rename = "asset_type",
		skip_serializing_if = "Vec::is_empty",
		serialize_with = "serialize_ticker_asset_types"
	)]
	pub asset_types: Vec<TickerAssetType>,
	/// 可选的单页返回条数，服务端默认值为 1000，最大值为 10000。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u16>,
	/// 可选的分页偏移量，服务端默认值为 0。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<u64>,
}

/// 标的列表获取接口的响应数据。
///
/// 接口地址：`GET /api/meta/tickers/list`。
pub type TickerListResponse = TickerSearchResponse;

/// A 股行情的 K 线周期。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum PriceInterval {
	/// 日 K，序列化为 `1d`。
	#[serde(rename = "1d")]
	Day1,
}

/// A 股历史 K 线的复权方式。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PriceAdjust {
	/// 不复权。
	None,
	/// 前复权。
	Forward,
	/// 后复权。
	Backward,
}

/// A 股行情快照接口的请求参数。
///
/// 接口地址：`GET /api/a-share/prices/snapshot`。
#[derive(Debug, Serialize)]
pub struct ASharePricesSnapshotRequest {
	/// 可选的逗号分隔同花顺代码列表；提供后服务端忽略分页参数。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub thscodes: Option<String>,
	/// 可选的全市场分页大小；省略时服务端默认值为 100。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u16>,
	/// 可选的全市场分页偏移量；省略时服务端默认值为 0。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<u64>,
}

/// A 股估值快照接口的请求参数。
///
/// 接口地址：`GET /api/a-share/valuations/snapshot`。
#[derive(Debug, Serialize)]
pub struct AShareValuationsSnapshotRequest {
	/// 以英文逗号分隔的 A 股完整同花顺代码列表。
	pub thscodes: String,
}

/// A 股估值快照接口的响应数据。
///
/// 接口地址：`GET /api/a-share/valuations/snapshot`。
#[derive(Debug, Deserialize)]
pub struct AShareValuationsSnapshotResponse {
	/// 数据就绪时间（毫秒）。
	pub timestamp: i64,
	/// 匹配到的股票数量。
	pub total: i64,
	/// 估值快照记录列表。
	pub item: Vec<AShareValuationSnapshotItem>,
}

/// 单条 A 股估值快照记录。
#[derive(Debug, Deserialize)]
pub struct AShareValuationSnapshotItem {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 不含交易所后缀的证券代码。
	pub ticker: String,
	/// 证券名称。
	pub name: String,
	/// 滚动市盈率。
	pub pe_ttm: Option<f64>,
	/// 单季度市盈率。
	pub pe_mrq: Option<f64>,
	/// 市净率。
	pub pb_mrq: Option<f64>,
	/// 滚动市销率。
	pub ps_ttm: Option<f64>,
	/// 滚动市现率。
	pub pcf_ttm: Option<f64>,
}

/// A 股或指数行情快照接口的响应数据。
/// 接口地址：`GET /api/a-share/prices/snapshot` 或
/// `GET /api/a-share-index/prices/snapshot`。
#[derive(Debug, Deserialize)]
pub struct PricesSnapshotResponse {
	/// 数据就绪时间（毫秒）；按显式代码列表查询时服务端返回 `null`。
	pub timestamp: Option<i64>,
	/// 全市场代码表总数，或显式请求的代码数量。
	pub total: i64,
	/// 行情快照记录列表。
	pub item: Vec<PriceSnapshotItem>,
}

/// 单条行情快照记录。
#[derive(Debug, Deserialize)]
pub struct PriceSnapshotItem {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 不含交易所后缀的证券代码。
	pub ticker: String,
	/// 最新成交价，单位为原始货币。
	pub last_price: f64,
	/// 相对前收盘价的涨跌额，单位为原始货币。
	pub price_change: f64,
	/// 涨跌幅百分比数值，例如 `1.74` 表示上涨 1.74%。
	pub price_change_ratio_pct: f64,
	/// 当日开盘价。
	pub open_price: f64,
	/// 当日最高价。
	pub high_price: f64,
	/// 当日最低价。
	pub low_price: f64,
	/// 前收盘价。
	pub prev_price: f64,
	/// 成交量，单位为股。
	pub volume: f64,
	/// 成交额，单位为原始货币。
	pub turnover: f64,
}

/// A 股历史 K 线接口的请求参数。
///
/// 接口地址：`GET /api/a-share/prices/historical`。
#[derive(Debug, Serialize)]
pub struct ASharePricesHistoricalRequest {
	/// 单只带交易所后缀的同花顺代码；不支持逗号分隔的多标的请求。
	pub thscode: String,
	/// K 线周期；当前服务端仅支持日 K。
	pub interval: PriceInterval,
	/// 查询起始时间，Unix 毫秒时间戳。
	pub start: i64,
	/// 查询结束时间，Unix 毫秒时间戳。
	pub end: i64,
	/// 可选的复权方式；省略时服务端默认前复权。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub adjust: Option<PriceAdjust>,
	/// 可选的分页偏移量；省略时服务端默认值为 0。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<u64>,
}

/// A 股历史 K 线接口的响应数据。
///
/// 接口地址：`GET /api/a-share/prices/historical`。
#[derive(Debug, Deserialize)]
pub struct ASharePricesHistoricalResponse {
	/// 数据就绪时间，为序列中最新 K 线的上游有效时间，单位为毫秒。
	pub timestamp: i64,
	/// K 线记录列表。
	pub item: Vec<PriceBarItem>,
}

/// A 股批量历史 K 线的周期。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ASharePricesHistoricalBatchInterval {
	/// 日线，序列化为 `1d`。
	#[serde(rename = "1d")]
	Day1,
	/// 周线，序列化为 `1w`。
	#[serde(rename = "1w")]
	Week1,
	/// 月线，序列化为 `1mo`。
	#[serde(rename = "1mo")]
	Month1,
}

/// A 股批量历史 K 线的请求参数。
#[derive(Debug, Serialize)]
pub struct ASharePricesHistoricalBatchRequest {
	/// 以英文逗号分隔的完整 A 股代码，去重前最多 10 项。
	pub thscodes: String,
	/// 整批使用的 K 线周期，支持日线、周线和月线。
	pub interval: ASharePricesHistoricalBatchInterval,
	/// 查询起点，非负 Unix 毫秒时间戳。
	pub start: i64,
	/// 查询终点，非负 Unix 毫秒时间戳。不得早于起点，窗口最长 10 个自然年。
	pub end: i64,
	/// 整批使用的复权方式，省略时服务端默认前复权。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub adjust: Option<PriceAdjust>,
}

/// A 股批量历史 K 线的响应数据。
#[derive(Debug, Deserialize)]
pub struct ASharePricesHistoricalBatchResponse {
	/// 整批使用的 K 线周期。
	pub interval: ASharePricesHistoricalBatchInterval,
	/// 整批使用的实际复权方式。
	pub adjust: PriceAdjust,
	/// 有效标的分组，按规范化后首次出现的代码顺序排列。
	pub item: Vec<ASharePricesHistoricalBatchGroup>,
}

/// A 股批量历史 K 线中单个标的的数据。
#[derive(Debug, Deserialize)]
pub struct ASharePricesHistoricalBatchGroup {
	/// 规范化后的完整 A 股代码。
	pub thscode: String,
	/// 最新一根 K 线的上游有效时间，单位为 Unix 毫秒。无记录时为 `null`。
	pub timestamp: Option<i64>,
	/// 该股的 K 线，按时间升序排列。无记录时为空列表。
	pub item: Vec<PriceBarItem>,
}

/// 单条 K 线记录。
#[derive(Debug, Deserialize)]
pub struct PriceBarItem {
	/// K 线日期，Unix 毫秒时间戳。
	pub date_ms: i64,
	/// 开盘价。
	pub open_price: f64,
	/// 最高价。
	pub high_price: f64,
	/// 最低价。
	pub low_price: f64,
	/// 收盘价。
	pub close_price: f64,
	/// 成交量，单位为股。
	pub volume: f64,
	/// 成交额，单位为原始货币。
	pub turnover: f64,
}

/// 市场数据导出接口的响应数据。
///
/// 三个导出接口均返回短时有效的 S3 预签名下载链接：
/// `GET /api/dump/market-dumps/daily-k/download-url`、
/// `GET /api/dump/market-dumps/daily-k-10d/download-url` 与
/// `GET /api/dump/market-dumps/adjustment-factors/download-url`。
#[derive(Debug, Deserialize)]
pub struct MarketDumpDownloadUrlResponse {
	/// 指向 Parquet 文件的短时有效预签名下载链接。
	pub presigned_url: String,
	/// 预签名下载链接的过期时间。
	pub presigned_url_expires_at: String,
	/// 预签名下载链接距离过期的秒数。
	pub expires_in_seconds: u64,
}

/// A 股复权因子事件流接口的请求参数。
///
/// 接口地址：`GET /api/a-share/corporate-actions/adjustment-factors`。
#[derive(Debug, Serialize)]
pub struct AdjustmentFactorsRequest {
	/// 单只带交易所后缀的同花顺代码。
	pub thscode: String,
	/// 可选的事件起始日，格式为 `YYYY-MM-DD`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub from: Option<String>,
	/// 可选的事件截止日，格式为 `YYYY-MM-DD`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub to: Option<String>,
}

/// A 股复权因子事件流接口的响应数据。
///
/// 接口地址：`GET /api/a-share/corporate-actions/adjustment-factors`。
#[derive(Debug, Deserialize)]
pub struct AdjustmentFactorsResponse {
	/// 本次返回所属标的的完整同花顺代码。
	pub thscode: String,
	/// 本次返回所属标的的纯证券代码。
	pub ticker: String,
	/// 按除权除息日降序排列的事件列表。
	pub item: Vec<AdjustmentFactorItem>,
}

/// 单条复权因子事件记录。
#[derive(Debug, Deserialize)]
pub struct AdjustmentFactorItem {
	/// 不含交易所后缀的证券代码。
	pub ticker: String,
	/// 除权除息日，Asia/Shanghai 零点的 Unix 毫秒时间戳。
	pub ex_date_ms: i64,
	/// 每股现金分红（税前，原始货币）；非现金事件为 0。
	pub dividend_per_share: f64,
	/// 每股送股比例，例如 `0.1` 表示每 10 股送 1 股。
	pub per_share_bonus: f64,
}

/// 财务报表的报告期类型。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FinancialPeriod {
	/// 年报，仅包含第四季度报告期。
	Annual,
	/// 季报，包含每个季度末报告期。
	Quarterly,
}

/// 三张财务报表共用的请求参数。
///
/// 接口地址：`GET /api/a-share/financials/income-statements`、
/// `GET /api/a-share/financials/balance-sheets` 与
/// `GET /api/a-share/financials/cash-flow-statements`。
#[derive(Debug, Serialize)]
pub struct FinancialStatementsRequest {
	/// 单只带交易所后缀的同花顺代码。
	pub thscode: String,
	/// 报告期类型。
	pub period: FinancialPeriod,
	/// 可选的最近报告期数；与 `start`、`end` 互斥，服务端默认值为 4。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u8>,
	/// 可选的时间区间起点，Unix 毫秒时间戳；必须与 `end` 同时提供。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub start: Option<i64>,
	/// 可选的时间区间终点，Unix 毫秒时间戳；必须与 `start` 同时提供。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub end: Option<i64>,
}

/// 财务报表共用的响应容器。
#[derive(Debug, Deserialize)]
pub struct FinancialStatementsResponse<T> {
	/// 本批报表中最大的报告期末时间，单位为毫秒。
	pub timestamp: i64,
	/// 报表记录列表，按报告期末降序排列。
	pub item: Vec<T>,
}

/// 三张财务报表记录共用的元数据。
#[derive(Debug, Deserialize)]
pub struct FinancialStatementMetadata {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 不含交易所后缀的证券代码。
	pub ticker: String,
	/// 请求报告期类型的回显值。
	pub period: FinancialPeriod,
	/// 财年，自然年。
	pub fiscal_year: i64,
	/// 财务报告季度标识：`FY`、`Q1`、`Q2`、`Q3` 或 `Q4`。
	pub fiscal_period: String,
	/// 披露日，Unix 毫秒时间戳。
	pub report_date_ms: i64,
	/// 报告期末，Asia/Shanghai 零点的 Unix 毫秒时间戳。
	pub period_end_ms: i64,
	/// 币种代码，A 股为 `CNY`。
	pub currency: String,
}

/// 利润表记录。
#[derive(Debug, Deserialize)]
pub struct IncomeStatementItem {
	/// 本期利润表的通用报告期元数据。
	#[serde(flatten)]
	pub metadata: FinancialStatementMetadata,
	/// 营业收入，原币元；未披露时为 `null`。
	pub operating_income: Option<f64>,
	/// 营业成本，原币元；未披露时为 `null`。
	pub operating_costs: Option<f64>,
	/// 营业总成本，原币元；未披露时为 `null`。
	pub operating_expenses: Option<f64>,
	/// 销售费用，原币元；未披露时为 `null`。
	pub sales_fee: Option<f64>,
	/// 管理费用，原币元；未披露时为 `null`。
	pub manage_fee: Option<f64>,
	/// 研发费用，原币元；未披露时为 `null`。
	pub research_and_development_expenses: Option<f64>,
	/// 营业利润，原币元；未披露时为 `null`。
	pub operating_profit: Option<f64>,
	/// 利息费用，原币元；未披露时为 `null`。
	pub interest_expenses: Option<f64>,
	/// 利润总额，原币元；未披露时为 `null`。
	pub profit_total: Option<f64>,
	/// 所得税费用，原币元；未披露时为 `null`。
	pub income_tax_expense: Option<f64>,
	/// 净利润，原币元；未披露时为 `null`。
	pub net_profit: Option<f64>,
	/// 归属于母公司股东的净利润，原币元；未披露时为 `null`。
	pub parent_holder_net_profit: Option<f64>,
	/// 基本每股收益，元每股；未披露时为 `null`。
	pub basic_eps: Option<f64>,
}

/// 资产负债表记录。
#[derive(Debug, Deserialize)]
pub struct BalanceSheetItem {
	/// 本期资产负债表的通用报告期元数据。
	#[serde(flatten)]
	pub metadata: FinancialStatementMetadata,
	/// 资产总计，原币元；未披露时为 `null`。
	pub assets_total: Option<f64>,
	/// 流动资产合计，原币元；未披露时为 `null`。
	pub total_current_assets: Option<f64>,
	/// 非流动资产合计，原币元；未披露时为 `null`。
	pub non_current_nets_total: Option<f64>,
	/// 货币资金，原币元；未披露时为 `null`。
	pub cash: Option<f64>,
	/// 应收账款，原币元；未披露时为 `null`。
	pub accounts_receivable: Option<f64>,
	/// 负债合计，原币元；未披露时为 `null`。
	pub total_debt: Option<f64>,
	/// 所有者权益（股东权益）合计，原币元；未披露时为 `null`。
	pub holder_equity_total: Option<f64>,
}

/// 现金流量表记录。
#[derive(Debug, Deserialize)]
pub struct CashFlowStatementItem {
	/// 本期现金流量表的通用报告期元数据。
	#[serde(flatten)]
	pub metadata: FinancialStatementMetadata,
	/// 经营活动产生的现金流量净额，原币元；未披露时为 `null`。
	pub act_cash_flow_net: Option<f64>,
	/// 投资活动产生的现金流量净额，原币元；未披露时为 `null`。
	pub invest_cash_flow_net: Option<f64>,
	/// 筹资活动产生的现金流量净额，原币元；未披露时为 `null`。
	pub financing_cash_flow_net: Option<f64>,
	/// 购建固定资产、无形资产和其他长期资产支付的现金，原币元；未披露时为 `null`。
	pub pay_fixed_assets_etc_cash: Option<f64>,
	/// 分配股利、利润或偿付利息支付的现金，原币元；未披露时为 `null`。
	pub pay_dividends_profits_interest_cash: Option<f64>,
	/// 现金及现金等价物净增加额，原币元；未披露时为 `null`。
	pub cash_equivalents_net_addition: Option<f64>,
}

/// A 股批量利润表的请求参数。
#[derive(Debug, Serialize)]
pub struct IncomeStatementsBatchRequest {
	/// 以英文逗号分隔的完整 A 股代码，去重前最多 10 项。
	pub thscodes: String,
	/// 报告期类型，年报仅取第四季度，季报取每个季度末。
	pub period: FinancialPeriod,
	/// 每只股票最近的报告期数，范围为 1 至 20，默认值为 4。与区间模式互斥。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u8>,
	/// 报告期末区间的起点，非负 Unix 毫秒时间戳。与 `end` 成对提供。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub start: Option<i64>,
	/// 报告期末区间的终点，非负 Unix 毫秒时间戳。不得早于起点，窗口最长 10 个自然年。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub end: Option<i64>,
}

/// A 股批量利润表的响应数据。
#[derive(Debug, Deserialize)]
pub struct IncomeStatementsBatchResponse {
	/// 有效标的分组，按规范化后首次出现的代码顺序排列。
	pub item: Vec<IncomeStatementsBatchGroup>,
}

/// A 股批量利润表中单只股票的数据。
#[derive(Debug, Deserialize)]
pub struct IncomeStatementsBatchGroup {
	/// 规范化后的完整 A 股代码。
	pub thscode: String,
	/// 本组最大的报告期末时间，单位为 Unix 毫秒。无记录时为 `null`。
	pub timestamp: Option<i64>,
	/// 该股的利润表，按报告期末降序排列。无记录时为空列表。
	pub item: Vec<IncomeStatementItem>,
}

/// A 股批量资产负债表的请求参数。
#[derive(Debug, Serialize)]
pub struct BalanceSheetsBatchRequest {
	/// 以英文逗号分隔的完整 A 股代码，去重前最多 10 项。
	pub thscodes: String,
	/// 报告期类型，年报仅取第四季度，季报取每个季度末。
	pub period: FinancialPeriod,
	/// 每只股票最近的报告期数，范围为 1 至 20，默认值为 4。与区间模式互斥。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u8>,
	/// 报告期末区间的起点，非负 Unix 毫秒时间戳。与 `end` 成对提供。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub start: Option<i64>,
	/// 报告期末区间的终点，非负 Unix 毫秒时间戳。不得早于起点，窗口最长 10 个自然年。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub end: Option<i64>,
}

/// A 股批量资产负债表的响应数据。
#[derive(Debug, Deserialize)]
pub struct BalanceSheetsBatchResponse {
	/// 有效标的分组，按规范化后首次出现的代码顺序排列。
	pub item: Vec<BalanceSheetsBatchGroup>,
}

/// A 股批量资产负债表中单只股票的数据。
#[derive(Debug, Deserialize)]
pub struct BalanceSheetsBatchGroup {
	/// 规范化后的完整 A 股代码。
	pub thscode: String,
	/// 本组最大的报告期末时间，单位为 Unix 毫秒。无记录时为 `null`。
	pub timestamp: Option<i64>,
	/// 该股的资产负债表，按报告期末降序排列。无记录时为空列表。
	pub item: Vec<BalanceSheetItem>,
}

/// A 股批量现金流量表的请求参数。
#[derive(Debug, Serialize)]
pub struct CashFlowStatementsBatchRequest {
	/// 以英文逗号分隔的完整 A 股代码，去重前最多 10 项。
	pub thscodes: String,
	/// 报告期类型，年报仅取第四季度，季报取每个季度末。
	pub period: FinancialPeriod,
	/// 每只股票最近的报告期数，范围为 1 至 20，默认值为 4。与区间模式互斥。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u8>,
	/// 报告期末区间的起点，非负 Unix 毫秒时间戳。与 `end` 成对提供。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub start: Option<i64>,
	/// 报告期末区间的终点，非负 Unix 毫秒时间戳。不得早于起点，窗口最长 10 个自然年。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub end: Option<i64>,
}

/// A 股批量现金流量表的响应数据。
#[derive(Debug, Deserialize)]
pub struct CashFlowStatementsBatchResponse {
	/// 有效标的分组，按规范化后首次出现的代码顺序排列。
	pub item: Vec<CashFlowStatementsBatchGroup>,
}

/// A 股批量现金流量表中单只股票的数据。
#[derive(Debug, Deserialize)]
pub struct CashFlowStatementsBatchGroup {
	/// 规范化后的完整 A 股代码。
	pub thscode: String,
	/// 本组最大的报告期末时间，单位为 Unix 毫秒。无记录时为 `null`。
	pub timestamp: Option<i64>,
	/// 该股的现金流量表，按报告期末降序排列。无记录时为空列表。
	pub item: Vec<CashFlowStatementItem>,
}

/// 财务指标接口的请求参数。
///
/// 接口地址：`GET /api/a-share/financials/indicators`。
#[derive(Debug, Serialize)]
pub struct FinancialIndicatorsRequest {
	/// 单只带交易所后缀的同花顺代码。
	pub thscode: String,
	/// 报告期，格式为 `yyyy-1`、`yyyy-2`、`yyyy-3` 或 `yyyy-4`。
	pub report: String,
}

/// 财务指标接口的响应数据。
///
/// 接口地址：`GET /api/a-share/financials/indicators`。
#[derive(Debug, Deserialize)]
pub struct FinancialIndicatorsResponse {
	/// 请求同花顺代码的回显值。
	pub thscode: String,
	/// 请求报告期的回显值。
	pub report: String,
	/// 成长、盈利、偿债、营运和现金流五类能力指标块。
	pub abilities: Vec<FinancialAbility>,
}

/// 一类财务能力指标。
#[derive(Debug, Deserialize)]
pub struct FinancialAbility {
	/// 能力标识，例如 `growth`、`profitability` 或 `cash-flow`。
	pub ability: String,
	/// 当前能力下的指标列表。
	pub indicators: Vec<FinancialIndicator>,
}

/// 单个财务指标值。
#[derive(Debug, Deserialize)]
pub struct FinancialIndicator {
	/// 指标 ID，例如 `total_assets_growth_ratio`。
	pub index_id: String,
	/// 指标原始数值字符串；上游缺失时为 `null`。
	pub value: Option<String>,
}

/// A 股交易日历的闭区间查询参数，单次最多十个自然年。
#[derive(Debug, Serialize)]
pub struct TradingDaysRangeRequest {
	/// 起始日期，格式为 `yyyyMMdd`，含当天。
	pub start_date: String,
	/// 结束日期，格式为 `yyyyMMdd`，含当天。
	pub end_date: String,
}

/// A 股交易日历接口的响应数据。
///
/// 接口地址：`GET /api/a-share/calendar/trading-days`。
#[derive(Debug, Deserialize)]
pub struct TradingDaysResponse {
	/// 数据就绪时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 按时间升序排列的交易日列表。
	pub item: Vec<TradingDayItem>,
}

/// 单个 A 股交易日。
#[derive(Debug, Deserialize)]
pub struct TradingDayItem {
	/// Asia/Shanghai 零点的 Unix 毫秒时间戳。
	pub date_ms: i64,
	/// `yyyyMMdd` 格式的可读交易日。
	pub date: String,
}

/// 同花顺指数目录标签。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ThsIndexTag {
	/// A 股概念指数。
	#[serde(rename = "cn_concept")]
	CnConcept,
	/// 区域指数。
	Region,
	/// 特色指数。
	Tszs,
	/// 行业指数。
	Industry,
}

/// 同花顺指数列表接口的请求参数。
///
/// 接口地址：`GET /api/a-share-index/catalog/ths-index-list`。
#[derive(Debug, Serialize)]
pub struct ThsIndexListRequest {
	/// 可选的指数标签；省略时服务端默认返回概念指数。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub tag: Option<ThsIndexTag>,
}

/// 同花顺指数列表接口的响应数据。
///
/// 接口地址：`GET /api/a-share-index/catalog/ths-index-list`。
#[derive(Debug, Deserialize)]
pub struct ThsIndexListResponse {
	/// 数据时间戳，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 同花顺指数列表。
	pub item: Vec<ThsIndexItem>,
}

/// 单个同花顺指数目录项。
#[derive(Debug, Deserialize)]
pub struct ThsIndexItem {
	/// 同花顺指数的完整同花顺代码。
	pub thscode: String,
	/// 同花顺指数展示名称。
	pub name: String,
}

/// 同花顺指数成分股接口的请求参数。
///
/// 接口地址：`GET /api/a-share-index/constituents/ths-stock-list`。
#[derive(Debug, Serialize)]
pub struct ThsIndexConstituentsRequest {
	/// 单只指数的完整同花顺代码。
	pub thscode: String,
}

/// 同花顺指数成分股接口的响应数据。
///
/// 接口地址：`GET /api/a-share-index/constituents/ths-stock-list`。
#[derive(Debug, Deserialize)]
pub struct ThsIndexConstituentsResponse {
	/// 数据时间戳，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 当前成分股列表。
	pub item: Vec<ThsIndexConstituentItem>,
}

/// 单个同花顺指数成分股。
#[derive(Debug, Deserialize)]
pub struct ThsIndexConstituentItem {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 不含交易所后缀的证券代码。
	pub ticker: String,
	/// 成分股展示名称。
	pub name: String,
}

/// 指数行情快照接口的请求参数。
///
/// 接口地址：`GET /api/a-share-index/prices/snapshot`。
#[derive(Debug, Serialize)]
pub struct IndexPricesSnapshotRequest {
	/// 必填的逗号分隔指数同花顺代码列表。
	pub thscodes: String,
	/// 为签名对齐保留的可选分页大小；服务端当前不使用。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u16>,
	/// 为签名对齐保留的可选分页偏移量；服务端当前不使用。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<u64>,
}

/// 指数历史 K 线接口的请求参数。
///
/// 接口地址：`GET /api/a-share-index/prices/historical`。
#[derive(Debug, Serialize)]
pub struct IndexPricesHistoricalRequest {
	/// 单只指数的完整同花顺代码。
	pub thscode: String,
	/// K 线周期；当前服务端仅支持日 K。
	pub interval: PriceInterval,
	/// 查询起始时间，Unix 毫秒时间戳。
	pub start: i64,
	/// 查询结束时间，Unix 毫秒时间戳。
	pub end: i64,
}

/// 指数历史 K 线接口的响应数据。
///
/// 接口地址：`GET /api/a-share-index/prices/historical`。
#[derive(Debug, Deserialize)]
pub struct IndexPricesHistoricalResponse {
	/// 数据就绪时间，为序列中最新 K 线的上游有效时间，单位为毫秒。
	pub timestamp: i64,
	/// 指数不存在复权语义，服务端固定返回 `null`。
	pub adjust: Option<PriceAdjust>,
	/// K 线记录列表。
	pub item: Vec<PriceBarItem>,
}

/// 指数批量历史 K 线的请求参数。
#[derive(Debug, Serialize)]
pub struct IndexPricesHistoricalBatchRequest {
	/// 以英文逗号分隔的完整指数代码，去重前最多 10 项。
	pub thscodes: String,
	/// 整批使用的 K 线周期，当前仅支持日线 `1d`。
	pub interval: PriceInterval,
	/// 查询起点，非负 Unix 毫秒时间戳。最早为上海查询日向前五个自然年的当地零点。
	pub start: i64,
	/// 查询终点，非负 Unix 毫秒时间戳。不得早于起点，区间须落在近五年的范围内。
	pub end: i64,
}

/// 指数批量历史 K 线的响应数据。
#[derive(Debug, Deserialize)]
pub struct IndexPricesHistoricalBatchResponse {
	/// 整批使用的 K 线周期，固定为日线 `1d`。
	pub interval: PriceInterval,
	/// 服务端固定返回 `null`。
	pub adjust: Option<PriceAdjust>,
	/// 有效指数分组，按规范化后首次出现的代码顺序排列。
	pub item: Vec<IndexPricesHistoricalBatchGroup>,
}

/// 指数批量历史 K 线中单个指数的数据。
#[derive(Debug, Deserialize)]
pub struct IndexPricesHistoricalBatchGroup {
	/// 规范化后的完整指数代码。
	pub thscode: String,
	/// 最新一根 K 线的上游有效时间，单位为 Unix 毫秒。无记录时为 `null`。
	pub timestamp: Option<i64>,
	/// 该指数的日 K 线，按时间升序排列。无记录时为空列表。
	pub item: Vec<PriceBarItem>,
}

/// 涨停股票池的排序字段。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitUpSortField {
	/// 按最新价排序。
	LastPrice,
	/// 按连板数排序。
	ContinueDayCnt,
	/// 按当前封单额排序。
	SealMoney,
	/// 按涨停时间排序。
	LimitUpTime,
}

/// 涨停股票池的排序方向。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
	/// 升序。
	Asc,
	/// 降序。
	Desc,
}

/// 涨停股票池接口的请求参数。
///
/// 接口地址：`GET /api/a-share/special-data/limit-up-pool`。
#[derive(Debug, Serialize)]
pub struct LimitUpPoolRequest {
	/// 可选的目标交易日，Asia/Shanghai 零点的 Unix 毫秒时间戳。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub date_ms: Option<i64>,
	/// 可选的页码；服务端默认值为 1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub page: Option<u32>,
	/// 可选的分页大小；服务端默认值为 50，最大为 200。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub size: Option<u16>,
	/// 可选的排序字段；服务端默认按最新价排序。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_field: Option<LimitUpSortField>,
	/// 可选的排序方向；服务端默认降序。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_dir: Option<SortDirection>,
}

/// 涨停股票池接口的响应数据。
///
/// 接口地址：`GET /api/a-share/special-data/limit-up-pool`。
#[derive(Debug, Deserialize)]
pub struct LimitUpPoolResponse {
	/// 数据就绪时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 分页信息。
	pub pagination: Pagination,
	/// 涨停股票列表。
	pub item: Vec<LimitUpPoolItem>,
}

/// 通用分页信息。
#[derive(Debug, Deserialize)]
pub struct Pagination {
	/// 总条数。
	pub total: i64,
	/// 总页数。
	pub pages: i64,
	/// 当前页大小。
	pub size: i64,
	/// 当前页码。
	pub page: i64,
}

/// 单个涨停股票池条目。
#[derive(Debug, Deserialize)]
pub struct LimitUpPoolItem {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 六位股票代码。
	pub ticker: String,
	/// 股票简称。
	pub name: String,
	/// 是否 ST，仅供展示。
	pub is_st: bool,
	/// 是否未开板新股，仅供展示。
	pub is_new: bool,
	/// 当前价格，单位为元。
	pub last_price: f64,
	/// 涨跌幅百分比数值。
	pub price_change_ratio_pct: f64,
	/// 涨停时间，格式为 `HH:MM`。
	pub limit_up_time: String,
	/// 涨停原因；上游空字符串被服务端标准化为 `null`。
	pub limit_up_reason: Option<String>,
	/// 连板文本，例如 `首板` 或 `5天4板`。
	pub continue_day_text: String,
	/// 连板计数。
	pub continue_day_cnt: i64,
	/// 当前封单额，单位为元。
	pub seal_money: f64,
	/// 峰值封单额，单位为元。
	pub max_seal_money: f64,
}

/// 连板天梯接口的响应数据。
///
/// 接口地址：`GET /api/a-share/special-data/limit-up-ladder`。
#[derive(Debug, Deserialize)]
pub struct LimitUpLadderResponse {
	/// 数据就绪时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 窗口元信息。
	pub window: LimitUpLadderWindow,
	/// 按交易日组织的连板矩阵。
	pub item: Vec<LimitUpLadderDay>,
}

/// 连板天梯的窗口元信息。
#[derive(Debug, Deserialize)]
pub struct LimitUpLadderWindow {
	/// 交易日窗口长度。
	pub length: i64,
	/// 窗口内交易日列表，按服务端顺序排列。
	pub date_list: Vec<String>,
	/// 每个板位的最大列表长度。
	pub board_caps: LimitUpBoardCaps,
}

/// 连板天梯各板位的最大展示数量。
#[derive(Debug, Deserialize)]
pub struct LimitUpBoardCaps {
	/// 二连板最大条数。
	pub two_board: i64,
	/// 三连板最大条数。
	pub three_board: i64,
	/// 四连板最大条数。
	pub four_board: i64,
	/// 五连板最大条数。
	pub five_board: i64,
	/// 六连板最大条数。
	pub six_board: i64,
	/// 七板及以上最大条数。
	pub seven_over: i64,
}

/// 连板天梯中的单个交易日。
#[derive(Debug, Deserialize)]
pub struct LimitUpLadderDay {
	/// 交易日，格式为 `yyyyMMdd`。
	pub date: String,
	/// 当日各板位的股票列表。
	pub boards: LimitUpLadderBoards,
}

/// 连板天梯的六个固定板位。
#[derive(Debug, Deserialize)]
pub struct LimitUpLadderBoards {
	/// 二连板股票列表。
	#[serde(default)]
	pub two_board: Vec<LimitUpLadderStock>,
	/// 三连板股票列表。
	#[serde(default)]
	pub three_board: Vec<LimitUpLadderStock>,
	/// 四连板股票列表。
	#[serde(default)]
	pub four_board: Vec<LimitUpLadderStock>,
	/// 五连板股票列表。
	#[serde(default)]
	pub five_board: Vec<LimitUpLadderStock>,
	/// 六连板股票列表。
	#[serde(default)]
	pub six_board: Vec<LimitUpLadderStock>,
	/// 七板及以上股票列表。
	#[serde(default)]
	pub seven_over: Vec<LimitUpLadderStock>,
}

/// 连板天梯中的单只股票。
#[derive(Debug, Deserialize)]
pub struct LimitUpLadderStock {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 六位股票代码。
	pub ticker: String,
	/// 股票简称。
	pub name: String,
	/// 连板数。
	pub board_num: i64,
	/// 次一交易日是否继续封板；最近交易日没有次日参考时为 `null`。
	pub seal_nextday: Option<bool>,
	/// 上游标记等级。
	pub sign_level: i64,
}

/// 热榜的统计周期。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RankingPeriod {
	/// 日榜或 24 小时级别榜单。
	Day,
	/// 小时级别榜单。
	Hour,
}

/// 飙升榜和 A 股热股榜单共用的请求参数。
///
/// 接口地址：`GET /api/a-share/special-data/skyrocket-list` 或
/// `GET /api/a-share/special-data/hot-stock-list`。
#[derive(Debug, Serialize)]
pub struct HotRankingRequest {
	/// 可选的榜单周期；省略时服务端默认值为 `day`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub period: Option<RankingPeriod>,
}

/// 飙升榜或 A 股热股榜单的响应数据。
#[derive(Debug, Deserialize)]
pub struct HotRankingResponse {
	/// 榜单时间戳，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 最多 30 条的榜单股票记录。
	pub item: Vec<HotRankingItem>,
}

/// 飙升榜或 A 股热股榜单中的单只股票。
#[derive(Debug, Deserialize)]
pub struct HotRankingItem {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 六位股票代码。
	pub ticker: String,
	/// 股票简称。
	pub name: String,
	/// 当前排名。
	pub rank: i64,
	/// 热度值，保留数据源原始字符串。
	pub heat: String,
	/// 排名变化；上游缺失时为 `null`。
	pub rank_change: Option<i64>,
	/// 排名趋势，例如 `up`、`down`、`flat` 或 `unknown`。
	pub rank_trend: String,
}

/// 历史热股排行接口的请求参数。
///
/// 接口地址：`GET /api/a-share/special-data/hot-stock-list-history`。
#[derive(Debug, Serialize)]
pub struct HotStockListHistoryRequest {
	/// 必填的目标自然日，格式为 `yyyy-MM-dd`。
	pub date: String,
}

/// 历史热股排行接口的响应数据。
///
/// 接口地址：`GET /api/a-share/special-data/hot-stock-list-history`。
#[derive(Debug, Deserialize)]
pub struct HotStockListHistoryResponse {
	/// 查询自然日，格式为 `yyyy-MM-dd`。
	pub date: String,
	/// 查询自然日 Asia/Shanghai 零点的 Unix 毫秒时间戳。
	pub date_ms: i64,
	/// 历史热股榜股票列表。
	pub item: Vec<HotStockHistoryItem>,
}

/// 历史热股榜中的单只股票。
#[derive(Debug, Deserialize)]
pub struct HotStockHistoryItem {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 六位股票代码。
	pub ticker: String,
	/// 股票简称。
	pub name: String,
	/// 当日热榜排名。
	pub rank: i64,
}

/// 个股热榜排名走势接口的请求参数。
///
/// 接口地址：`GET /api/a-share/special-data/hot-stock-rank-trend`。
#[derive(Debug, Serialize)]
pub struct HotStockRankTrendRequest {
	/// 单只带交易所后缀的同花顺代码。
	pub thscode: String,
	/// 必填的起始自然日，格式为 `yyyy-MM-dd`。
	pub start_date: String,
	/// 必填的结束自然日，格式为 `yyyy-MM-dd`。
	pub end_date: String,
}

/// 个股热榜排名走势接口的响应数据。
///
/// 接口地址：`GET /api/a-share/special-data/hot-stock-rank-trend`。
#[derive(Debug, Deserialize)]
pub struct HotStockRankTrendResponse {
	/// 起始自然日 Asia/Shanghai 零点的 Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 日线排名走势点位。
	pub item: Vec<HotStockRankTrendItem>,
}

/// 个股热榜排名走势中的单个日线点位。
#[derive(Debug, Deserialize)]
pub struct HotStockRankTrendItem {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 六位股票代码。
	pub ticker: String,
	/// 自然日，格式为 `yyyy-MM-dd`。
	pub date: String,
	/// 对应自然日 Asia/Shanghai 零点的 Unix 毫秒时间戳。
	pub date_ms: i64,
	/// 当日热榜排名。
	pub rank: i64,
}

/// 个股异动原因标签。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AnomalyTag {
	/// 涨停。
	LimitUp,
	/// 跌停。
	LimitDown,
	/// 大涨。
	SharpRise,
	/// 大跌。
	SharpFall,
	/// 快速拉升。
	RapidRally,
	/// 快速下挫。
	RapidDecline,
}

/// 个股异动原因列表接口的请求参数。
///
/// 接口地址：`GET /api/a-share/special-data/anomaly-analysis-list`。
#[derive(Debug, Serialize)]
pub struct AnomalyAnalysisListRequest {
	/// 可选的逗号分隔异动标签列表；多个标签之间为 OR 关系。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub tag_codes: Option<String>,
}

/// 按股票查询个股异动原因接口的请求参数。
///
/// 接口地址：`GET /api/a-share/special-data/anomaly-analysis-stock`。
#[derive(Debug, Serialize)]
pub struct AnomalyAnalysisStockRequest {
	/// 必填的逗号分隔同花顺代码列表，去重前最多 50 个代码。
	pub thscodes: String,
}

/// 个股异动原因接口的响应数据。
///
/// 接口地址：`GET /api/a-share/special-data/anomaly-analysis-list` 或
/// `GET /api/a-share/special-data/anomaly-analysis-stock`。
#[derive(Debug, Deserialize)]
pub struct AnomalyAnalysisResponse {
	/// 数据时间戳，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 个股异动原因列表。
	pub item: Vec<AnomalyAnalysisItem>,
}

/// 单条个股异动原因记录。
#[derive(Debug, Deserialize)]
pub struct AnomalyAnalysisItem {
	/// 股票名称。
	pub stock_name: String,
	/// 异动解读内容。
	pub analysis_content: String,
	/// 关键词列表；无关键词时为空数组。
	pub keyword_list: Vec<String>,
	/// 带交易所后缀的同花顺代码。
	pub thscode: String,
	/// 异动标签展示名称。
	pub tag_name: String,
}

/// 龙虎榜榜单类型。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DragonTigerBoardType {
	/// 全部榜单。
	All,
	/// 机构榜。
	Org,
	/// 游资榜。
	#[serde(rename = "hot_money")]
	HotMoney,
}

/// 龙虎榜榜单接口的请求参数。
///
/// 接口地址：`GET /api/a-share/special-data/dragon-tiger-list`。
#[derive(Debug, Serialize)]
pub struct DragonTigerListRequest {
	/// 可选的榜单类型；省略时服务端默认返回全部榜单。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub board_type: Option<DragonTigerBoardType>,
	/// 可选的目标交易日，格式为 `yyyy-MM-dd`；省略时服务端选择最近可用交易日。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub date: Option<String>,
}

/// 龙虎榜榜单接口的响应数据。
///
/// 接口地址：`GET /api/a-share/special-data/dragon-tiger-list`。
#[derive(Debug, Deserialize)]
pub struct DragonTigerListResponse {
	/// 目标交易日 Asia/Shanghai 零点的 Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 实际返回的榜单类型：`all`、`org` 或 `hot_money`。
	pub board_type: String,
	/// 实际查询交易日，格式为 `yyyy-MM-dd`。
	pub trade_date: String,
	/// 上游记录数；同一股票可同时出现当日榜和三日榜。
	pub count: i64,
	/// 按股票去重后的数量。
	pub stock_count: i64,
	/// 股票维度榜单；游资榜时为空数组。
	pub stock_items: Vec<DragonTigerStockItem>,
	/// 游资维度聚合榜单；普通榜单时为空数组。
	pub hot_money_items: Vec<DragonTigerHotMoneyItem>,
}

/// 龙虎榜股票记录中的概念标签。
#[derive(Debug, Deserialize)]
pub struct DragonTigerConcept {
	/// 概念名称。
	pub name: String,
}

/// 龙虎榜股票维度记录。
#[derive(Debug, Deserialize)]
pub struct DragonTigerStockItem {
	/// 带交易所后缀的完整同花顺代码。
	pub thscode: String,
	/// 六位股票代码。
	pub ticker: String,
	/// 股票简称。
	pub name: String,
	/// 所属概念列表。
	#[serde(default)]
	pub concept_list: Vec<DragonTigerConcept>,
	/// 当日涨跌幅，小数形式。
	pub change: f64,
	/// 龙虎榜净买入金额，单位为元。
	pub net_value: f64,
	/// 龙虎榜净买入占比，小数形式。
	pub net_rate: f64,
	/// 同花顺人气排名，数值越小越靠前。
	pub hot_rank: i64,
	/// 买方金额，单位为元。
	pub buy_value: f64,
	/// 卖方金额，单位为元。
	pub sell_value: f64,
	/// 涨跌停原因。
	pub limit_reason: String,
	/// 上榜区间天数，1 表示当日榜，3 表示三日榜。
	pub range_days: i64,
	/// 机构净买入金额，单位为元。
	pub org_net_value: Option<f64>,
	/// 机构净买入占比，小数形式。
	pub org_net_rate: Option<f64>,
	/// 买入机构数。
	pub org_buy_num: Option<i64>,
	/// 卖出机构数。
	pub org_sell_num: Option<i64>,
	/// 成交金额，单位为元。
	pub amount: Option<f64>,
	/// 股票维度游资合计净买入金额，单位为元。
	pub hot_money_net_value: Option<f64>,
	/// 股票维度游资合计净买入占比，小数形式。
	pub hot_money_net_rate: Option<f64>,
	/// 当前游资在当前股票上的净买入金额，单位为元。
	pub hot_money_item_net_value: Option<f64>,
	/// 当前游资在当前股票上的净买入占比，小数形式。
	pub hot_money_item_net_rate: Option<f64>,
}

/// 龙虎榜游资维度聚合记录。
#[derive(Debug, Deserialize)]
pub struct DragonTigerHotMoneyItem {
	/// 游资名称。
	pub name: String,
	/// 聚合净买入金额，单位为元。
	pub buying: f64,
	/// 该游资关联的股票记录。
	pub rows: Vec<DragonTigerStockItem>,
}

/// 基金类型。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FundType {
	/// 场外公募基金。
	Otc,
	/// ETF 或 LOF 等场内基金。
	Exchange,
	/// 公募 REITs。
	Reits,
}

/// 基金持有人数据的份额合并口径。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FundMergeScope {
	/// 分别返回合并和独立份额的最新记录。
	All,
	/// 合并份额披露口径。
	Merged,
	/// 独立份额披露口径。
	Separate,
}

/// 基金持有人结构接口的请求参数。
#[derive(Debug, Serialize)]
pub struct FundHoldersDetailRequest {
	/// 基金类型。
	pub fund_type: FundType,
	/// 完整基金同花顺代码。
	pub thscode: String,
	/// 可选的份额合并口径；省略时服务端返回全部口径。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub merge_scope: Option<FundMergeScope>,
}

/// 基金持有人结构接口的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundHoldersDetailResponse {
	/// 返回记录中最新的报告日，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 持有人结构记录。
	pub item: Vec<FundHoldersItem>,
}

/// 单条基金持有人结构记录。
#[derive(Debug, Deserialize)]
pub struct FundHoldersItem {
	/// 实际披露口径。
	pub merge_scope: FundMergeScope,
	/// 报告日，Unix 毫秒时间戳。
	pub report_date_ms: i64,
	/// 机构投资者占比，百分数原值。
	pub ins_position: f64,
	/// 基金份额持有人户数。
	pub holder_amount: i64,
	/// 平均每户持有基金份额。
	pub avg_holder_share: f64,
	/// 个人投资者占比，百分数原值。
	pub psnl_rate: f64,
	/// 管理人员工持有比例，百分数原值。
	pub mgmt_staff_hold_rate: f64,
}

/// 基金重仓股接口的请求参数。
#[derive(Debug, Serialize)]
pub struct FundPortfolioHoldingsRequest {
	/// 基金类型。
	pub fund_type: FundType,
	/// 完整基金同花顺代码。
	pub thscode: String,
}

/// 基金重仓股接口的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioHoldingsResponse {
	/// 数据时间戳，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 重仓股票列表。
	pub item: Vec<FundHoldingItem>,
}

/// 单条基金重仓股票记录。
#[derive(Debug, Deserialize)]
pub struct FundHoldingItem {
	/// 持仓股票的完整同花顺代码。
	pub thscode: String,
	/// 持仓股票的纯代码。
	pub ticker: String,
	/// 持仓股票名称。
	pub stock_name: String,
	/// 占基金净值比例，百分数原值。
	pub hold_ratio: f64,
}

/// 场内 ETF 和 LOF 行情快照接口的请求参数。
#[derive(Debug, Serialize)]
pub struct FundMarketSnapshotRequest {
	/// 1 至 100 个完整 ETF 或 LOF 代码，以英文逗号分隔。
	pub thscode: String,
}

/// 场内 ETF 和 LOF 行情快照接口的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundMarketSnapshotResponse {
	/// 快照的上游有效时间；无有效数据时为 `null`。
	pub timestamp: Option<i64>,
	/// 行情快照记录。
	pub item: Vec<FundMarketSnapshotItem>,
}

/// 单条 ETF 或 LOF 行情快照记录。
#[derive(Debug, Deserialize)]
pub struct FundMarketSnapshotItem {
	/// ETF 或 LOF 的完整同花顺代码。
	pub thscode: String,
	/// 不含交易所后缀的基金代码。
	pub ticker: String,
	/// 最新价。
	pub last_price: f64,
	/// 开盘价。
	pub open_price: f64,
	/// 最高价。
	pub high_price: f64,
	/// 最低价。
	pub low_price: f64,
	/// 昨收价。
	pub prev_price: f64,
	/// 涨跌幅，百分数原值。
	pub price_change_ratio_pct: f64,
	/// 涨跌额。
	pub price_change: f64,
	/// 振幅，百分数原值。
	pub price_amplitude_ratio_pct: f64,
	/// 成交量。
	pub volume: f64,
	/// 成交额。
	pub turnover: f64,
	/// 换手率，百分数原值。
	pub turnover_ratio_pct: f64,
}

/// 单只 ETF 历史日 K 线接口的请求参数。
#[derive(Debug, Serialize)]
pub struct FundMarketHistoricalRequest {
	/// 单只 ETF 的完整同花顺代码。
	pub thscode: String,
	/// K 线周期；省略时服务端默认日 K。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub interval: Option<PriceInterval>,
	/// 查询起始时间，Unix 毫秒时间戳。
	pub start: i64,
	/// 查询结束时间，Unix 毫秒时间戳。
	pub end: i64,
}

/// 单只 ETF 历史日 K 线接口的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundMarketHistoricalResponse {
	/// 数据就绪时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 请求中的 ETF 同花顺代码。
	pub thscode: String,
	/// K 线周期，当前固定为 `1d`。
	pub interval: PriceInterval,
	/// 服务端固定返回 `null`，价格字段采用前复权口径。
	pub adjust: Option<PriceAdjust>,
	/// 前复权历史日 K 线记录。
	pub item: Vec<PriceBarItem>,
}

/// ETF 批量历史日 K 线的请求参数。
#[derive(Debug, Serialize)]
pub struct FundMarketHistoricalBatchRequest {
	/// 以英文逗号分隔的完整 ETF 代码，去重前最多 10 项。
	pub thscodes: String,
	/// K 线周期，当前仅支持日线 `1d`，省略时服务端使用日线。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub interval: Option<PriceInterval>,
	/// 查询起点，非负 Unix 毫秒时间戳。
	pub start: i64,
	/// 查询终点，非负 Unix 毫秒时间戳。不得早于起点，窗口最长五个自然年。
	pub end: i64,
}

/// ETF 批量历史日 K 线的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundMarketHistoricalBatchResponse {
	/// 整批使用的 K 线周期，固定为日线 `1d`。
	pub interval: PriceInterval,
	/// 服务端固定返回 `null`，价格采用前复权口径。
	pub adjust: Option<PriceAdjust>,
	/// 有效 ETF 分组，按规范化后首次出现的代码顺序排列。
	pub item: Vec<FundMarketHistoricalBatchGroup>,
}

/// ETF 批量历史日 K 线中单只 ETF 的数据。
#[derive(Debug, Deserialize)]
pub struct FundMarketHistoricalBatchGroup {
	/// 规范化后的完整 ETF 代码。
	pub thscode: String,
	/// 最新一根 K 线的上游有效时间，单位为 Unix 毫秒。无记录时为 `null`。
	pub timestamp: Option<i64>,
	/// 该 ETF 的前复权日 K 线，按时间升序排列。无记录时为空列表。
	pub item: Vec<PriceBarItem>,
}

/// 基金净值查询的时间范围。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FundNavRange {
	/// 近一周。
	Week,
	/// 近一月。
	Month,
	/// 近三月。
	Tmonth,
	/// 近半年。
	Hyear,
	/// 近一年。
	Year,
	/// 近两年。
	Twoyear,
	/// 近三年。
	Tyear,
	/// 近五年。
	Fyear,
}

/// 基金净值类型。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum FundNavType {
	/// 单位净值。
	#[serde(rename = "unit")]
	Unit,
	/// 复权净值。
	#[serde(rename = "adj")]
	Adjusted,
	/// 同时返回单位净值和复权净值。
	#[serde(rename = "unit,adj")]
	Both,
}

/// 基金净值接口的请求参数。
#[derive(Debug, Serialize)]
pub struct FundPerformanceNavRequest {
	/// 基金类型。
	pub fund_type: FundType,
	/// 完整基金同花顺代码。
	pub thscode: String,
	/// 可选的净值时间范围；省略时仅返回最新一条。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub range: Option<FundNavRange>,
	/// 可选的净值类型；省略时由服务端返回两种净值。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub nav_type: Option<FundNavType>,
}

/// 基金净值接口的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPerformanceNavResponse {
	/// 数据时间戳，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 净值记录。
	pub item: Vec<FundNavItem>,
}

/// 单条基金净值记录。
#[derive(Debug, Deserialize)]
pub struct FundNavItem {
	/// 净值日期，Unix 毫秒时间戳。
	pub nav_date: i64,
	/// 单位净值；未请求时不返回。
	pub unit_nav: Option<f64>,
	/// 复权净值；未请求时不返回。
	pub adj_nav: Option<f64>,
}

/// 基金区间收益接口的请求参数。
#[derive(Debug, Serialize)]
pub struct FundPerformanceReturnsRequest {
	/// 基金类型。
	pub fund_type: FundType,
	/// 完整基金同花顺代码。
	pub thscode: String,
}

/// 基金区间收益接口的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPerformanceReturnsResponse {
	/// 数据时间戳，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 区间收益记录。
	pub item: Vec<FundReturnsItem>,
}

/// 单条基金区间收益记录。
#[derive(Debug, Deserialize)]
pub struct FundReturnsItem {
	/// 近一月收益率，百分数原值。
	pub return_month: Option<f64>,
	/// 近三月收益率，百分数原值。
	pub return_tmonth: Option<f64>,
	/// 近半年收益率，百分数原值。
	pub return_hyear: Option<f64>,
	/// 近一年收益率，百分数原值。
	pub return_year: Option<f64>,
	/// 近三年收益率，百分数原值。
	pub return_tyear: Option<f64>,
	/// 近五年收益率，百分数原值。
	pub return_fyear: Option<f64>,
	/// 今年以来收益率，百分数原值。
	pub return_nowyear: Option<f64>,
	/// 成立以来收益率，百分数原值。
	pub return_now: Option<f64>,
}

/// 基金基本资料接口的请求参数。
#[derive(Debug, Serialize)]
pub struct FundProfileDetailRequest {
	/// 基金类型。
	pub fund_type: FundType,
	/// 完整基金同花顺代码。
	pub thscode: String,
}

/// 基金基本资料接口的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundProfileDetailResponse {
	/// 数据时间戳，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 基金基本资料记录。
	pub item: Vec<FundProfileItem>,
}

/// 单条基金基本资料记录。
#[derive(Debug, Deserialize)]
pub struct FundProfileItem {
	/// 完整基金同花顺代码。
	pub thscode: String,
	/// 纯基金代码。
	pub ticker: String,
	/// 基金名称。
	pub fund_name: Option<String>,
	/// 成立日期，Unix 毫秒时间戳。
	pub estab_date: Option<i64>,
	/// 基金管理人名称。
	pub mgmt_name: Option<String>,
	/// 基金经理姓名。
	pub manager_name: Option<String>,
}

/// 个股反查接口支持的指数分类。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StockSectorType {
	/// 概念板块。
	CnConcept,
	/// 行业板块。
	Industry,
	/// 地域板块。
	Region,
	/// 特色指数。
	Tszs,
}

/// [个股反查行业与板块](https://fuyao.aicubes.cn/docs/api-reference/a-share-index/#stock-sector-memberships)的查询参数。
#[derive(Debug, Serialize)]
pub struct ThsIndexListByStockRequest {
	/// 1 至 100 个完整个股代码，以英文逗号分隔。上限按去重前的数量计算。
	pub thscode: String,
	/// 可筛选单一分类，省略时查询全部四类。
	#[serde(rename = "type", skip_serializing_if = "Option::is_none")]
	pub sector_type: Option<StockSectorType>,
}

/// [个股反查行业与板块](https://fuyao.aicubes.cn/docs/api-reference/a-share-index/#stock-sector-memberships)的响应数据。
#[derive(Debug, Deserialize)]
pub struct ThsIndexListByStockResponse {
	/// 个股分组，按规范化输入顺序返回。
	pub item: Vec<ThsIndexListByStockGroup>,
}

/// 单只个股匹配的行业与板块。
#[derive(Debug, Deserialize)]
pub struct ThsIndexListByStockGroup {
	/// 规范化后的完整个股代码。
	pub thscode: String,
	/// 匹配的行业与板块，去重后按分类和代码升序排列。
	pub index_list: Vec<ThsIndexListByStockItem>,
}

/// 个股所属的一个行业或板块。
#[derive(Debug, Deserialize)]
pub struct ThsIndexListByStockItem {
	/// 行业或板块的标准代码。
	pub thscode: String,
	/// 行业或板块的名称。
	pub name: String,
	/// 行业或板块的分类。
	#[serde(rename = "type")]
	pub sector_type: StockSectorType,
}

/// 跌停股票池支持的排序字段。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitDownSortField {
	/// 最后跌停时间。
	LastLimitTime,
	/// 首次跌停时间。
	FirstLimitTime,
	/// 最新价。
	LastPrice,
	/// 涨跌幅。
	PriceChangeRatioPct,
	/// 换手率。
	TurnoverRatioPct,
}

/// 跌停股票池的排序方向。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LimitDownSortDirection {
	/// 升序。
	Asc,
	/// 降序。
	Desc,
}

/// [跌停股票池](https://fuyao.aicubes.cn/docs/api-reference/limit-up-data/#跌停股票池)的查询参数。
#[derive(Debug, Default, Serialize)]
pub struct LimitDownPoolRequest {
	/// 交易日在上海时区零点的 Unix 毫秒时间戳，默认使用当前自然日。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub date_ms: Option<i64>,
	/// 从 1 开始的页码，默认为 1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub page: Option<u32>,
	/// 每页条数，范围为 1 至 200，默认为 50。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub size: Option<u16>,
	/// 排序字段，默认按最后跌停时间排序。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_field: Option<LimitDownSortField>,
	/// 排序方向，支持 `asc` 和 `desc`，默认降序。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_dir: Option<LimitDownSortDirection>,
}

/// [跌停股票池](https://fuyao.aicubes.cn/docs/api-reference/limit-up-data/#跌停股票池)的响应数据。
#[derive(Debug, Deserialize)]
pub struct LimitDownPoolResponse {
	/// 数据就绪时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 跌停股票池分页信息。
	pub pagination: LimitDownPoolPagination,
	/// 当前页的跌停股票。
	pub item: Vec<LimitDownPoolItem>,
}

/// 跌停股票池分页信息。
#[derive(Debug, Deserialize)]
pub struct LimitDownPoolPagination {
	/// 记录总数。
	pub total: i64,
	/// 总页数。
	pub pages: i64,
	/// 每页条数。
	pub size: i64,
	/// 从 1 开始的当前页码。
	pub page: i64,
}

/// 单只跌停股票。
#[derive(Debug, Deserialize)]
pub struct LimitDownPoolItem {
	/// 完整同花顺代码。
	pub thscode: String,
	/// 纯股票代码。
	pub ticker: String,
	/// 股票名称。
	pub name: String,
	/// 最新价。
	pub last_price: f64,
	/// 涨跌幅，百分数原值。
	pub price_change_ratio_pct: f64,
	/// 首次跌停时间，格式为上海时区 `HH:mm`。
	pub first_limit_time: String,
	/// 最后跌停时间，格式为上海时区 `HH:mm`。
	pub last_limit_time: String,
	/// 换手率，百分数原值。
	pub turnover_ratio_pct: f64,
}

/// 炸板股票池支持的排序字段。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitBreakSortField {
	/// 涨跌幅。
	PriceChangeRatioPct,
	/// 开板次数。
	OpenTimes,
	/// 最新价。
	LastPrice,
	/// 换手率。
	TurnoverRatioPct,
	/// 成交额。
	Turnover,
}

/// 炸板股票池的排序方向。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LimitBreakSortDirection {
	/// 升序。
	Asc,
	/// 降序。
	Desc,
}

/// [炸板股票池](https://fuyao.aicubes.cn/docs/api-reference/limit-up-data/#炸板股票池)的查询参数。
#[derive(Debug, Default, Serialize)]
pub struct LimitBreakPoolRequest {
	/// 交易日在上海时区零点的 Unix 毫秒时间戳，默认使用当前自然日。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub date_ms: Option<i64>,
	/// 从 1 开始的页码，默认为 1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub page: Option<u32>,
	/// 每页条数，范围为 1 至 200，默认为 50。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub size: Option<u16>,
	/// 排序字段，默认按涨跌幅排序。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_field: Option<LimitBreakSortField>,
	/// 排序方向，支持 `asc` 和 `desc`，默认降序。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_dir: Option<LimitBreakSortDirection>,
}

/// [炸板股票池](https://fuyao.aicubes.cn/docs/api-reference/limit-up-data/#炸板股票池)的响应数据。
#[derive(Debug, Deserialize)]
pub struct LimitBreakPoolResponse {
	/// 数据就绪时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 炸板股票池分页信息。
	pub pagination: LimitBreakPoolPagination,
	/// 当前页的炸板股票。
	pub item: Vec<LimitBreakPoolItem>,
}

/// 炸板股票池分页信息。
#[derive(Debug, Deserialize)]
pub struct LimitBreakPoolPagination {
	/// 记录总数。
	pub total: i64,
	/// 总页数。
	pub pages: i64,
	/// 每页条数。
	pub size: i64,
	/// 从 1 开始的当前页码。
	pub page: i64,
}

/// 单只炸板股票。
#[derive(Debug, Deserialize)]
pub struct LimitBreakPoolItem {
	/// 完整同花顺代码。
	pub thscode: String,
	/// 纯股票代码。
	pub ticker: String,
	/// 股票名称。
	pub name: String,
	/// 最新价。
	pub last_price: f64,
	/// 涨跌幅，百分数原值。
	pub price_change_ratio_pct: f64,
	/// 开板次数。
	pub open_times: i64,
	/// 首次封板时间，格式为上海时区 `HH:mm`。
	pub first_seal_time: Option<String>,
	/// 最后封板时间，格式为上海时区 `HH:mm`。
	pub last_seal_time: Option<String>,
	/// 换手率，百分数原值。
	pub turnover_ratio_pct: f64,
	/// 成交额。
	pub turnover: f64,
}

/// [涨停强度与晋级统计](https://fuyao.aicubes.cn/docs/api-reference/limit-up-statistics/)的查询参数。
#[derive(Debug, Default, Serialize)]
pub struct LimitUpStatisticsRequest {
	/// 查询日期，格式为 `yyyy-MM-dd`，范围为最近一年。省略时使用当天或最近交易日。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub date: Option<String>,
}

/// [涨停强度与晋级统计](https://fuyao.aicubes.cn/docs/api-reference/limit-up-statistics/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct LimitUpStatisticsResponse {
	/// 采样时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 数据所属交易日。
	pub trade_date: String,
	/// 封板率，小数比例。
	pub seal_rate: Option<f64>,
	/// 触及涨停后开板的股票家数。
	pub open_stock_count: i64,
	/// 封板股票家数。
	pub limit_up_stock_count: i64,
	/// 触及涨停的股票家数，用作封板率的分母。
	pub touched_limit_up_stock_count: i64,
	/// 页面展示的连板档位。
	pub page_boards: Vec<LimitUpStatisticsPageBoard>,
	/// 按实际连板数统计的股票家数。
	pub exact_boards: Vec<LimitUpStatisticsExactBoard>,
}

/// 涨停统计中页面展示的连板档位。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum LimitUpStatisticsBoardLevel {
	/// 首板。
	One,
	/// 二连板。
	Two,
	/// 三连板。
	Three,
	/// 四连板。
	Four,
	/// 五连板及以上。
	FivePlus,
}

/// 涨停统计中一个页面档位的记录。
#[derive(Debug, Deserialize)]
pub struct LimitUpStatisticsPageBoard {
	/// 连板档位。
	pub board_level: LimitUpStatisticsBoardLevel,
	/// 当前档位的股票家数。
	pub stock_count: i64,
	/// 当前档位的晋级率，小数比例。首板返回 `null`。
	pub promotion_rate: Option<f64>,
}

/// 涨停统计中一个精确连板数的记录。
#[derive(Debug, Deserialize)]
pub struct LimitUpStatisticsExactBoard {
	/// 实际连板数，至少为 2。
	pub board_num: i64,
	/// 恰好达到该连板数的股票家数。
	pub stock_count: i64,
}

/// 集合竞价快照的查询阶段。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AuctionSnapshotStage {
	/// 实时阶段。
	Live,
	/// 终态。
	Final,
}

/// [A 股集合竞价快照](https://fuyao.aicubes.cn/docs/api-reference/auction/#a股集合竞价快照)的查询参数。
#[derive(Debug, Serialize)]
pub struct AShareAuctionSnapshotRequest {
	/// 一个或多个完整 A 股代码，以英文逗号分隔。上限为去重前的 100 个代码。
	pub thscodes: String,
	/// 集合竞价阶段，默认查询终态。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub stage: Option<AuctionSnapshotStage>,
}

/// [A 股集合竞价快照](https://fuyao.aicubes.cn/docs/api-reference/auction/#a股集合竞价快照)的响应数据。
#[derive(Debug, Deserialize)]
pub struct AShareAuctionSnapshotResponse {
	/// 响应组装时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 服务端返回的集合竞价阶段。
	pub auction_phase: String,
	/// 服务端返回的数据状态，例如 `ready` 或 `not_ready`。
	pub data_status: String,
	/// 返回的标的数量。
	pub total: i64,
	/// 集合竞价快照，按请求顺序去重返回。
	pub item: Vec<AShareAuctionSnapshotItem>,
}

/// 单只 A 股的集合竞价快照。
#[derive(Debug, Deserialize)]
pub struct AShareAuctionSnapshotItem {
	/// 完整同花顺代码。
	pub thscode: String,
	/// 纯股票代码。
	pub ticker: String,
	/// 股票名称。
	pub name: String,
	/// 竞价价格。
	pub auction_price: Option<f64>,
	/// 竞价涨跌幅，百分数原值。
	pub auction_pct: Option<f64>,
	/// 竞价成交量。
	pub auction_volume: Option<f64>,
	/// 竞价成交额。
	pub auction_amount: Option<f64>,
	/// 竞价未匹配量。
	pub auction_unmatched: Option<f64>,
	/// 竞价换手率，百分数原值。
	pub auction_turnover_pct: Option<f64>,
	/// 竞价成交量相对昨日成交量的比例，百分数原值。
	pub auction_yesterday_ratio_pct: Option<f64>,
	/// 竞价量比。
	pub auction_volume_ratio: Option<f64>,
	/// 前收盘价。
	pub pre_close_price: Option<f64>,
	/// 开盘价。
	pub open_price: Option<f64>,
	/// 最新价。
	pub last_price: Option<f64>,
	/// 流通市值。
	pub float_market_cap: Option<f64>,
}

/// [短线风向标竞价基准](https://fuyao.aicubes.cn/docs/api-reference/auction/#短线风向标竞价基准)的查询参数。
#[derive(Debug, Default, Serialize)]
pub struct AShareAuctionShortTermBenchmarkRequest {
	/// 查询日期，格式为 `yyyy-MM-dd`，省略或传空字符串时使用上海时区当日。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub date: Option<String>,
}

/// [短线风向标竞价基准](https://fuyao.aicubes.cn/docs/api-reference/auction/#短线风向标竞价基准)的响应数据。
#[derive(Debug, Deserialize)]
pub struct AShareAuctionShortTermBenchmarkResponse {
	/// 响应组装时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 最终查询日期，格式为 `yyyy-MM-dd`。
	pub date: String,
	/// 最终查询日期在上海时区零点的 Unix 毫秒时间戳。
	pub date_ms: i64,
	/// 短线风向标竞价基准明细。
	pub item: Vec<AShareAuctionShortTermBenchmarkItem>,
}

/// 一只短线风向标个股的竞价基准。
#[derive(Debug, Deserialize)]
pub struct AShareAuctionShortTermBenchmarkItem {
	/// 完整同花顺代码。
	pub thscode: String,
	/// 纯股票代码。
	pub ticker: String,
	/// 股票简称。
	pub name: String,
	/// 集合竞价涨跌幅，百分数原值。
	pub auction_pct: f64,
	/// 短线风向标标签列表。
	pub tags: Vec<String>,
}

/// [集合竞价个股机会筛选](https://fuyao.aicubes.cn/docs/api-reference/auction-opportunities/#集合竞价个股机会筛选)的查询参数。
#[derive(Debug, Default, Serialize)]
pub struct AuctionStockOpportunitiesRequest {
	/// 查询日期，格式为 `yyyy-MM-dd`，须属于集合竞价可选交易日期。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub date: Option<String>,
	/// 英文逗号分隔的机会类型码（`68710` 至 `68727`），省略时查询全部类型。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub warn_types: Option<String>,
	/// 市场范围。支持 `a_share`、`sh_sz_main`、`sh_a`、`sz_a`、`gem` 和 `star`，默认 `a_share`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub market: Option<String>,
	/// 是否排除 ST 股票，默认为 `false`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub exclude_st: Option<bool>,
	/// 英文逗号分隔的完整 A 股代码，最多 50 个。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub thscodes: Option<String>,
	/// 排序字段，支持 `warn_time` 和 `warn_type`，默认 `warn_time`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_by: Option<String>,
	/// 排序方向，支持 `asc` 和 `desc`，默认降序。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_order: Option<String>,
	/// 从 1 开始的页码，默认为 1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub page: Option<u32>,
	/// 每页条数，范围为 1 至 20，默认为 20。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub size: Option<u16>,
}

/// 集合竞价个股机会的数据模式。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AuctionStockOpportunitiesMode {
	/// 实时数据。
	RealTime,
	/// 历史数据。
	History,
}

/// [集合竞价个股机会筛选](https://fuyao.aicubes.cn/docs/api-reference/auction-opportunities/#集合竞价个股机会筛选)的响应数据。
#[derive(Debug, Deserialize)]
pub struct AuctionStockOpportunitiesResponse {
	/// 快照采样时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 数据所属交易日。
	pub trade_date: String,
	/// 数据模式。
	pub mode: AuctionStockOpportunitiesMode,
	/// 当前页的个股机会。
	pub item: Vec<AuctionStockOpportunitiesItem>,
	/// 集合竞价个股机会分页信息。
	pub pagination: AuctionStockOpportunitiesPagination,
}

/// 集合竞价个股机会分页信息。
#[derive(Debug, Deserialize)]
pub struct AuctionStockOpportunitiesPagination {
	/// 从 1 开始的当前页码。
	pub page: i64,
	/// 每页条数。
	pub size: i64,
	/// 记录总数，数据源未提供时为 `null`。
	pub total: Option<i64>,
	/// 是否还有下一页。
	pub has_next: bool,
}

/// 一条集合竞价个股机会。
#[derive(Debug, Deserialize)]
pub struct AuctionStockOpportunitiesItem {
	/// 完整同花顺代码。
	pub thscode: String,
	/// 六位股票代码。
	pub ticker: String,
	/// 股票名称。
	pub name: String,
	/// 原始异动类型码。
	pub warn_type: String,
	/// 异动类型名称，未知类型时为 `null`。
	pub warn_name: Option<String>,
	/// 异动发生时间，单位为 Unix 毫秒。
	pub warn_timestamp: i64,
	/// 匹配价，单位为元。
	pub bid_price: Option<f64>,
	/// 竞价涨幅，小数比例。
	pub bid_change_ratio: Option<f64>,
	/// 竞价金额，单位为元。
	pub bid_amount: Option<f64>,
	/// 昨日成交额，单位为元。
	pub previous_amount: Option<f64>,
	/// 竞价量，保留上游返回尺度。
	pub bid_volume: Option<f64>,
	/// 昨日成交量，保留上游返回尺度。
	pub previous_volume: Option<f64>,
	/// 异动说明原值。
	pub explain: Option<String>,
	/// 评级原值。
	pub grade: Option<String>,
	/// 关联板块，保留上游 JSON 结构。
	pub related_block: Option<serde_json::Value>,
}

/// [集合竞价可选交易日期](https://fuyao.aicubes.cn/docs/api-reference/auction-opportunities/#集合竞价可选交易日期)的空请求。
#[derive(Debug, Default, Serialize)]
pub struct AuctionOpportunityDatesRequest {}

/// [集合竞价可选交易日期](https://fuyao.aicubes.cn/docs/api-reference/auction-opportunities/#集合竞价可选交易日期)的响应数据。
#[derive(Debug, Deserialize)]
pub struct AuctionOpportunityDatesResponse {
	/// 采样时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 数据源更新时间，单位为 Unix 毫秒。
	pub source_updated_at: Option<i64>,
	/// 可用交易日期，按日期升序排列。
	pub dates: Vec<String>,
	/// 默认历史查询日期。
	pub latest_date: String,
}

/// A 股新股发行与申购接口的市场分组。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AShareIpoCalendarMarket {
	/// 沪深市场。
	ShSz,
	/// 北交所市场。
	Bj,
}

/// A 股新股发行与申购接口的发行阶段。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AShareIpoCalendarStatus {
	/// 即将申购。
	Upcoming,
	/// 可申购。
	Subscribable,
	/// 待上市。
	AwaitingListing,
}

/// [A 股新股发行与申购](https://fuyao.aicubes.cn/docs/api-reference/a-share-ipo/)的查询参数。
#[derive(Debug, Serialize)]
pub struct AShareIpoCalendarListRequest {
	/// 市场分组。
	pub market: AShareIpoCalendarMarket,
	/// 发行阶段。
	pub status: AShareIpoCalendarStatus,
}

/// [A 股新股发行与申购](https://fuyao.aicubes.cn/docs/api-reference/a-share-ipo/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct AShareIpoCalendarListResponse {
	/// 市场分组。
	pub market: AShareIpoCalendarMarket,
	/// 发行阶段。
	pub status: AShareIpoCalendarStatus,
	/// 新股发行与申购记录。
	pub item: Vec<AShareIpoCalendarListItem>,
}

/// 一只新股的发行与申购记录。
#[derive(Debug, Deserialize)]
pub struct AShareIpoCalendarListItem {
	/// 完整同花顺代码。
	pub thscode: Option<String>,
	/// 发行股票的纯代码。
	pub ticker: String,
	/// 股票名称。
	pub name: String,
	/// 申购代码。
	pub subscription_code: Option<String>,
	/// 申购日期。
	pub subscription_date: Option<String>,
	/// 上市日期。
	pub listing_date: Option<String>,
	/// 发行价，单位为元，未确定时为 `null`。
	pub issue_price: Option<f64>,
}

/// [龙虎榜营业部经典战绩](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-department/#营业部经典战绩)的查询参数。
#[derive(Debug, Serialize)]
pub struct DragonTigerDepartmentClassicRecordRequest {
	/// 营业部业务标识。
	pub department_id: String,
}

/// [龙虎榜营业部经典战绩](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-department/#营业部经典战绩)的响应数据。
#[derive(Debug, Deserialize)]
pub struct DragonTigerDepartmentClassicRecordResponse {
	/// 查询使用的营业部业务标识。
	pub department_id: String,
	/// 营业部名称。
	pub department_name: Option<String>,
	/// 组织业务标识。
	pub organization_id: Option<String>,
	/// 代表战绩，缺失时为 `null`。
	pub classic_record: Option<DragonTigerDepartmentClassicRecord>,
}

/// 龙虎榜营业部的一条代表战绩。
#[derive(Debug, Deserialize)]
pub struct DragonTigerDepartmentClassicRecord {
	/// 完整股票代码。
	pub thscode: Option<String>,
	/// 股票名称。
	pub name: Option<String>,
	/// 几天几板的原始描述。
	pub board_pattern: Option<String>,
}

/// [龙虎榜营业部历史上榜记录](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-department/#营业部历史上榜记录)的查询参数。
#[derive(Debug, Serialize)]
pub struct DragonTigerDepartmentHistoryRequest {
	/// 营业部业务标识。
	pub department_id: String,
	/// 从 1 开始的页码，默认为 1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub page: Option<u32>,
	/// 每页条数，范围为 1 至 30，默认为 30。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub size: Option<u16>,
	/// 净买入金额档位，单位为元，支持 500 万、3000 万、5000 万或 1 亿。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub min_net_buy_amount: Option<i64>,
	/// 排序字段，支持 `trade_date`、`change_ratio` 和 `net_buy_amount`，默认 `trade_date`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_field: Option<String>,
	/// 排序方向，支持 `asc` 和 `desc`，默认降序。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sort_dir: Option<String>,
}

/// [龙虎榜营业部历史上榜记录](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-department/#营业部历史上榜记录)的响应数据。
#[derive(Debug, Deserialize)]
pub struct DragonTigerDepartmentHistoryResponse {
	/// 当前页的历史上榜记录。
	pub item: Vec<DragonTigerDepartmentHistoryItem>,
	/// 历史上榜记录分页信息。
	pub pagination: DragonTigerDepartmentHistoryPagination,
}

/// 龙虎榜营业部历史上榜记录分页信息。
#[derive(Debug, Deserialize)]
pub struct DragonTigerDepartmentHistoryPagination {
	/// 从 1 开始的当前页码。
	pub page: i64,
	/// 每页条数。
	pub size: i64,
	/// 记录总数，数据源未提供时为 `null`。
	pub total: Option<i64>,
	/// 是否还有下一页。
	pub has_next: bool,
}

/// 龙虎榜营业部的一条历史上榜记录。
#[derive(Debug, Deserialize)]
pub struct DragonTigerDepartmentHistoryItem {
	/// 完整股票代码，保留上游的空字符串或 `null`。
	pub thscode: Option<String>,
	/// 股票名称，保留上游的空字符串或 `null`。
	pub name: Option<String>,
	/// 上榜交易日。
	pub trade_date: String,
	/// 当日涨跌幅，小数比例。
	pub change_ratio: Option<f64>,
	/// 净买入金额，单位为元。
	pub net_buy_amount: Option<f64>,
	/// 上游榜单区间码。
	pub rank_type: i64,
}

/// [个股龙虎榜机构交易详情](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-institution/)的查询参数。
#[derive(Debug, Serialize)]
pub struct DragonTigerStockInstitutionRequest {
	/// 单只 A 股的完整同花顺代码。
	pub thscode: String,
	/// 查询日期，格式为 `yyyy-MM-dd`，范围为最近一年。省略时使用最近已完成的交易日。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub date: Option<String>,
	/// 上榜统计区间，支持 1 日或 3 日。省略时返回两类实际记录。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub range_days: Option<u8>,
}

/// [个股龙虎榜机构交易详情](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-institution/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct DragonTigerStockInstitutionResponse {
	/// 完整股票代码。
	pub thscode: String,
	/// 查询交易日。
	pub trade_date: String,
	/// 按上榜统计区间返回的机构交易明细。
	pub item: Vec<DragonTigerStockInstitutionItem>,
}

/// 个股龙虎榜中一个上榜区间的机构交易明细。
#[derive(Debug, Deserialize)]
pub struct DragonTigerStockInstitutionItem {
	/// 上榜统计区间的交易日数。
	pub range_days: i64,
	/// 区间开始日期。
	pub start_date: String,
	/// 区间结束日期。
	pub end_date: String,
	/// 机构买入汇总金额，单位为元。
	pub org_buy_value: Option<f64>,
	/// 机构卖出汇总金额，单位为元。
	pub org_sell_value: Option<f64>,
	/// 机构净买入金额，单位为元。
	pub org_net_value: Option<f64>,
	/// 买入机构数。
	pub org_buy_num: Option<i64>,
	/// 卖出机构数。
	pub org_sell_num: Option<i64>,
	/// 机构净买入比例，小数比例。
	pub org_net_rate: Option<f64>,
	/// 买入席位及其营业部名称列表。
	pub buy_departments: Vec<DragonTigerStockInstitutionDepartment>,
	/// 卖出席位及其营业部名称列表。
	pub sell_departments: Vec<DragonTigerStockInstitutionDepartment>,
}

/// 个股龙虎榜机构交易明细中的席位标识。
#[derive(Debug, Deserialize)]
pub struct DragonTigerStockInstitutionDepartment {
	/// 营业部业务标识。
	pub department_id: String,
	/// 营业部名称。
	pub name: Option<String>,
}

/// 异动监控的记录范围。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AbnormalMonitorState {
	/// 当前监控。
	Current,
	/// 历史监控。
	History,
}

/// [异动监控](https://fuyao.aicubes.cn/docs/api-reference/abnormal-monitor/)的查询参数。
#[derive(Debug, Default, Serialize)]
pub struct AbnormalMonitorListRequest {
	/// 监控记录范围，默认查询当前监控。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub state: Option<AbnormalMonitorState>,
	/// 从 1 开始的页码，默认为 1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub page: Option<u32>,
	/// 每页条数，范围为 1 至 30，默认为 30。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub size: Option<u16>,
}

/// [异动监控](https://fuyao.aicubes.cn/docs/api-reference/abnormal-monitor/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct AbnormalMonitorListResponse {
	/// 当前页的监控记录。
	pub item: Vec<AbnormalMonitorListItem>,
	/// 监控记录分页信息。
	pub pagination: AbnormalMonitorListPagination,
}

/// 异动监控记录分页信息。
#[derive(Debug, Deserialize)]
pub struct AbnormalMonitorListPagination {
	/// 从 1 开始的当前页码。
	pub page: i64,
	/// 每页条数。
	pub size: i64,
	/// 记录总数，数据源未提供时为 `null`。
	pub total: Option<i64>,
	/// 是否还有下一页。
	pub has_next: bool,
}

/// 单只股票的一条异动监控记录。
#[derive(Debug, Deserialize)]
pub struct AbnormalMonitorListItem {
	/// 完整股票代码，保留上游的空字符串或 `null`。
	pub thscode: Option<String>,
	/// 股票名称，保留上游的空字符串或 `null`。
	pub name: Option<String>,
	/// 监控开始日期，单位为 Unix 毫秒。
	pub start_date_ms: i64,
	/// 监控结束日期，单位为 Unix 毫秒。
	pub end_date_ms: Option<i64>,
	/// 上游监控类型码。
	pub monitor_type: i64,
	/// 监控标签，类型 1 和 2 为严重异动，其余类型为重点监控。
	pub monitor_label: String,
}

/// [基金经理详情](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#基金经理详情)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundManagersDetailRequest {
	/// 基金经理 ID。
	pub manager_id: String,
}

/// [基金经理详情](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#基金经理详情)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundManagersDetailResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 匹配的基金经理详情。
	pub item: Vec<FundManagersDetailItem>,
}

/// 基金经理详情的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundManagersDetailItem {
	/// 基金经理 ID。
	pub manager_id: String,
	/// 基金经理姓名。
	pub manager_name: String,
	/// 性别。
	pub sex: Option<String>,
	/// 学历。
	pub degree: Option<String>,
	/// 基金公司 ID。
	pub company_id: Option<String>,
	/// 基金公司名称。
	pub company_name: Option<String>,
	/// 基金经理履历。
	pub resume: Option<String>,
	/// 头像链接。
	pub photo_url: Option<String>,
	/// 年化收益率，保留上游百分数原值。
	pub annual_return_pct: Option<f64>,
	/// 最大收益率，保留上游百分数原值。
	pub maximum_return_pct: Option<f64>,
	/// 雷达图对比数据，元素保留上游 JSON 结构。
	pub radar_comparison: Option<Vec<Value>>,
}

/// [基金经理从业经历](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#从业经历)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundManagersExperienceRequest {
	/// 基金经理 ID。
	pub manager_id: String,
}

/// [基金经理从业经历](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#从业经历)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundManagersExperienceResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 基金经理从业经历。
	pub item: Vec<FundManagersExperienceItem>,
}

/// 基金经理从业经历的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundManagersExperienceItem {
	/// 获奖经历，保留上游数组或对象结构。
	pub awards: Option<Value>,
	/// 代表性重仓资产，保留上游对象结构。
	pub heavy_assets: Map<String, Value>,
	/// 投资与从业经历，保留上游对象结构。
	pub investment_history: Map<String, Value>,
}

/// [基金经理投资风格](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#投资风格)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundManagersInvestmentStyleRequest {
	/// 基金经理 ID。
	pub manager_id: String,
}

/// [基金经理投资风格](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#投资风格)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundManagersInvestmentStyleResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 基金经理的投资风格记录。
	pub item: Vec<FundManagersInvestmentStyleItem>,
}

/// 基金经理投资风格的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundManagersInvestmentStyleItem {
	/// 代表基金的完整同花顺代码。
	pub representative_fund_thscode: Option<String>,
	/// 代表基金的纯代码。
	pub representative_fund_ticker: Option<String>,
	/// 代表基金名称。
	pub representative_fund_name: Option<String>,
	/// 基金经理的投资理念。
	pub investment_idea: Option<String>,
	/// 基金经理管理的基金总规模。
	pub total_fund_scale: Option<f64>,
	/// 行业偏好，保留上游数组或对象结构。
	pub industry_preferences: Option<Value>,
}

/// 基金经理业绩的统计区间。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FundManagersPerformanceRange {
	/// 近一个月（`month`）。
	Month,
	/// 近三个月（`tmonth`）。
	Tmonth,
	/// 近一年（`year`）。
	Year,
	/// 今年以来（`nowyear`）。
	Nowyear,
	/// 完整业绩区间（`now`）。
	Now,
}

/// [基金经理业绩](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#基金经理业绩)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundManagersPerformanceRequest {
	/// 基金经理 ID。
	pub manager_id: String,
	/// 业绩统计区间。
	pub range: FundManagersPerformanceRange,
}

/// [基金经理业绩](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#基金经理业绩)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundManagersPerformanceResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 所选区间内的逐日收益记录。
	pub item: Vec<FundManagersPerformanceItem>,
}

/// 基金经理业绩的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundManagersPerformanceItem {
	/// 业绩数据日期，单位为 Unix 毫秒。
	pub date_ms: i64,
	/// 基金经理收益率，百分数原值。
	pub manager_return_pct: f64,
	/// 同类收益率，百分数原值。
	pub peer_return_pct: f64,
	/// 基准收益率，百分数原值。
	pub benchmark_return_pct: f64,
}

/// [基金历史股票持仓](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金历史股票持仓)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPortfolioStockHistoryRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
	/// 报告类型，可通过对应持仓的报告日期接口查询。
	pub report_type: String,
	/// 报告截止日期，格式为 `yyyy-MM-dd`。
	pub end_date: String,
}

/// [基金历史股票持仓](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金历史股票持仓)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioStockHistoryResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 指定报告期的股票持仓。
	pub item: Vec<FundPortfolioStockHistoryItem>,
}

/// 基金历史股票持仓的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioStockHistoryItem {
	/// 持仓标的的完整同花顺代码。
	pub thscode: String,
	/// 持仓标的的纯代码。
	pub ticker: String,
	/// 持仓标的名称。
	pub name: String,
	/// 资产类型，此接口返回 `stock`。
	pub asset_type: String,
	/// 持仓占比，百分数原值。
	pub hold_ratio: f64,
	/// 持仓市值。
	pub market_value: f64,
	/// 报告期内的增减比例，百分数原值。
	pub period_increase_pct: f64,
	/// 持仓排名，前十大为 1 至 10，其余为 `null`。
	pub rank: Option<i64>,
	/// 报告类型。
	pub report_type: String,
	/// 报告截止日期，单位为 Unix 毫秒。
	pub end_date_ms: i64,
}

/// [基金历史债券持仓](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金历史债券持仓)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPortfolioBondHistoryRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
	/// 报告类型，可通过对应持仓的报告日期接口查询。
	pub report_type: String,
	/// 报告截止日期，格式为 `yyyy-MM-dd`。
	pub end_date: String,
}

/// [基金历史债券持仓](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金历史债券持仓)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioBondHistoryResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 指定报告期的债券持仓。
	pub item: Vec<FundPortfolioBondHistoryItem>,
}

/// 基金历史债券持仓的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioBondHistoryItem {
	/// 持仓标的的完整同花顺代码。
	pub thscode: String,
	/// 持仓标的的纯代码。
	pub ticker: String,
	/// 持仓标的名称。
	pub name: String,
	/// 资产类型，此接口返回 `bond`。
	pub asset_type: String,
	/// 持仓占比，百分数原值。
	pub hold_ratio: f64,
	/// 持仓市值。
	pub market_value: f64,
	/// 报告期内的增减比例，百分数原值。
	pub period_increase_pct: f64,
	/// 持仓排名，前十大为 1 至 10，其余为 `null`。
	pub rank: Option<i64>,
	/// 报告类型。
	pub report_type: String,
	/// 报告截止日期，单位为 Unix 毫秒。
	pub end_date_ms: i64,
}

/// [基金股票持仓报告日期](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金股票持仓报告日期)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPortfolioStockReportDatesRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
	/// 可选的报告类型过滤条件。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub report_type: Option<String>,
}

/// [基金股票持仓报告日期](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金股票持仓报告日期)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioStockReportDatesResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 可查询股票持仓的报告期。
	pub item: Vec<FundPortfolioStockReportDatesItem>,
}

/// 基金股票持仓报告日期的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioStockReportDatesItem {
	/// 报告类型代码。
	pub report_type: String,
	/// 报告类型的中文名称。
	pub report_type_name: String,
	/// 报告期开始日期，单位为 Unix 毫秒。
	pub start_date_ms: i64,
	/// 报告期结束日期，单位为 Unix 毫秒。
	pub end_date_ms: i64,
}

/// [基金债券持仓报告日期](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金债券持仓报告日期)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPortfolioBondReportDatesRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
	/// 可选的报告类型过滤条件。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub report_type: Option<String>,
}

/// [基金债券持仓报告日期](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金债券持仓报告日期)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioBondReportDatesResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 可查询债券持仓的报告期。
	pub item: Vec<FundPortfolioBondReportDatesItem>,
}

/// 基金债券持仓报告日期的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioBondReportDatesItem {
	/// 报告类型代码。
	pub report_type: String,
	/// 报告类型的中文名称。
	pub report_type_name: String,
	/// 报告期开始日期，单位为 Unix 毫秒。
	pub start_date_ms: i64,
	/// 报告期结束日期，单位为 Unix 毫秒。
	pub end_date_ms: i64,
}

/// [基金资产配置](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金资产配置)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPortfolioAssetAllocationRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
}

/// [基金资产配置](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金资产配置)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioAssetAllocationResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 基金各报告期的资产配置。
	pub item: Vec<FundPortfolioAssetAllocationItem>,
}

/// 基金资产配置的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioAssetAllocationItem {
	/// 报告日期，单位为 Unix 毫秒。
	pub report_date_ms: i64,
	/// 股票资产占比，百分数原值。
	pub stock_ratio_pct: f64,
	/// 债券资产占比，百分数原值。
	pub bond_ratio_pct: f64,
	/// 存款占比，百分数原值。
	pub deposit_ratio_pct: f64,
	/// 其他资产占比，百分数原值。
	pub other_ratio_pct: f64,
}

/// [基金行业配置](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金行业配置)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPortfolioIndustryAllocationRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
}

/// [基金行业配置](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金行业配置)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioIndustryAllocationResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 按报告期和行业列出的配置比例。
	pub item: Vec<FundPortfolioIndustryAllocationItem>,
}

/// 基金行业配置的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPortfolioIndustryAllocationItem {
	/// 配置数据所属报告期。
	pub report_period: String,
	/// 行业名称。
	pub industry_name: String,
	/// 对应行业的配置比例，百分数原值。
	pub ratio_pct: f64,
}

/// [基金财务指标](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金财务指标)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundFinancialsIndicatorsRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
}

/// [基金财务指标](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金财务指标)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundFinancialsIndicatorsResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 各报告期的财务指标。
	pub item: Vec<FundFinancialsIndicatorsItem>,
}

/// 基金财务指标的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundFinancialsIndicatorsItem {
	/// 报告期开始日期，单位为 Unix 毫秒。
	pub start_date_ms: i64,
	/// 报告期结束日期，单位为 Unix 毫秒。
	pub end_date_ms: i64,
	/// 报告发布日期，单位为 Unix 毫秒。
	pub publish_date_ms: i64,
	/// 可分配利润。
	pub distribution_profit: Option<f64>,
	/// 本期利润。
	pub current_profit: Option<f64>,
	/// 本期收入。
	pub current_income: Option<f64>,
	/// 每份可分配利润。
	pub distribution_share_profit: Option<f64>,
	/// 平均净值利润率。
	pub average_nav_profit_margin: Option<f64>,
	/// 平均每份基金的本期利润。
	pub average_share_current_profit: Option<f64>,
	/// 单位净值。
	pub share_nav: Option<f64>,
	/// 累计单位净值。
	pub sum_share_nav: Option<f64>,
	/// 基金资产净值。
	pub asset_nav: Option<f64>,
	/// 累计净值增长率。
	pub sum_nav_rate: Option<f64>,
	/// 净值增长率。
	pub nav_rate: Option<f64>,
}

/// [基金利润表](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金利润表)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundFinancialsIncomeStatementsRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
}

/// [基金利润表](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金利润表)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundFinancialsIncomeStatementsResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 各报告期的利润表。
	pub item: Vec<FundFinancialsIncomeStatementsItem>,
}

/// 基金利润表的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundFinancialsIncomeStatementsItem {
	/// 报告期开始日期，单位为 Unix 毫秒。
	pub start_date_ms: i64,
	/// 报告期结束日期，单位为 Unix 毫秒。
	pub end_date_ms: i64,
	/// 报告发布日期，单位为 Unix 毫秒。
	pub publish_date_ms: i64,
	/// 收入。
	pub income: Option<f64>,
	/// 收入合计。
	pub total_income: Option<f64>,
	/// 投资收益。
	pub investment_income: Option<f64>,
	/// 股票投资收益。
	pub stock_investment_income: Option<f64>,
	/// 债券投资收益。
	pub bond_investment_income: Option<f64>,
	/// 基金投资收益。
	pub fund_investment_income: Option<f64>,
	/// 股利收入。
	pub dividend_income: Option<f64>,
	/// 利息收入。
	pub interest_income: Option<f64>,
	/// 公允价值变动收益。
	pub fair_value_income: Option<f64>,
	/// 汇兑收益。
	pub exchange_income: Option<f64>,
	/// 其他收入。
	pub other_income: Option<f64>,
	/// 费用。
	pub fee: Option<f64>,
	/// 费用合计。
	pub total_fee: Option<f64>,
	/// 管理人报酬。
	pub manager_reward: Option<f64>,
	/// 托管费。
	pub custodian_fee: Option<f64>,
	/// 交易成本。
	pub transaction_cost: Option<f64>,
	/// 税费。
	pub tax_surcharge: Option<f64>,
	/// 利润总额。
	pub total_profit: Option<f64>,
	/// 净利润。
	pub net_profit: Option<f64>,
}

/// [基金资产负债表](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金资产负债表)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundFinancialsBalanceSheetsRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
}

/// [基金资产负债表](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金资产负债表)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundFinancialsBalanceSheetsResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 各报告期的资产负债表。
	pub item: Vec<FundFinancialsBalanceSheetsItem>,
}

/// 基金资产负债表的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundFinancialsBalanceSheetsItem {
	/// 报告期开始日期，单位为 Unix 毫秒。
	pub start_date_ms: i64,
	/// 报告期结束日期，单位为 Unix 毫秒。
	pub end_date_ms: i64,
	/// 报告发布日期，单位为 Unix 毫秒。
	pub publish_date_ms: i64,
	/// 资产合计。
	pub total_assets: Option<f64>,
	/// 银行存款。
	pub bank_deposit: Option<f64>,
	/// 基金投资。
	pub fund_investment: Option<f64>,
	/// 股票投资。
	pub stock_investment: Option<f64>,
	/// 债券投资。
	pub bond_investment: Option<f64>,
	/// 交易性金融资产。
	pub transactional_financial_assets: Option<f64>,
	/// 其他资产。
	pub other_assets: Option<f64>,
	/// 负债合计。
	pub total_liability: Option<f64>,
	/// 其他负债。
	pub other_liability: Option<f64>,
	/// 所有者权益合计。
	pub owner_total_equity: Option<f64>,
	/// 未分配利润。
	pub undistributed_profit: Option<f64>,
	/// 负债和所有者权益合计。
	pub liability_and_owner_equity: Option<f64>,
}

/// [基金最新净值快照](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金最新净值快照)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPerformanceNavSnapshotRequest {
	/// 1 至 20 个带市场后缀的基金代码，以英文逗号分隔。
	pub thscodes: String,
}

/// [基金最新净值快照](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金最新净值快照)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPerformanceNavSnapshotResponse {
	/// 各基金的最新净值快照。
	pub item: Vec<FundPerformanceNavSnapshotItem>,
}

/// 基金最新净值快照的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPerformanceNavSnapshotItem {
	/// 带市场后缀的完整基金代码。
	pub thscode: String,
	/// 最新单位净值，保留四位小数，缺失时省略。
	pub unit_nav: Option<f64>,
	/// 最新复权净值，保留四位小数，缺失时省略。
	pub adj_nav: Option<f64>,
}

/// [基金历史业绩指标](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金历史业绩指标)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPerformanceIndicatorsHistoricalRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
	/// 查询开始时间，单位为 Unix 毫秒。
	pub start: i64,
	/// 查询结束时间，单位为 Unix 毫秒。
	pub end: i64,
}

/// [基金历史业绩指标](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金历史业绩指标)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPerformanceIndicatorsHistoricalResponse {
	/// 上游数据时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 查询区间内的日频指标记录。
	pub item: Vec<FundPerformanceIndicatorsHistoricalItem>,
}

/// 基金历史业绩指标的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPerformanceIndicatorsHistoricalItem {
	/// 指标日期，单位为 Unix 毫秒。
	pub date_ms: i64,
	/// 净值波动指标（RSI）。
	pub rsi_pct: f64,
	/// 趋势强弱指标（唐奇安通道）。
	pub donchian_channel: f64,
	/// 跟踪指数滚动市盈率（PE TTM）的近五年估值分位。
	pub track_index_pe_ttm_five_year_percentile: f64,
}

/// [基金最大回撤](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金最大回撤)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundPerformanceDrawdownsRequest {
	/// 单只基金的完整代码，与 `thscodes` 二选一。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub thscode: Option<String>,
	/// 1 至 20 个完整基金代码，以英文逗号分隔，与 `thscode` 二选一。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub thscodes: Option<String>,
}

/// [基金最大回撤](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金最大回撤)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundPerformanceDrawdownsResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 各基金在不同区间的最大回撤。
	pub item: Vec<FundPerformanceDrawdownsItem>,
}

/// 基金最大回撤的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundPerformanceDrawdownsItem {
	/// 带市场后缀的完整基金代码。
	pub thscode: String,
	/// 基金纯代码。
	pub ticker: String,
	/// 近一周最大回撤，非负百分数原值。
	pub week: Option<f64>,
	/// 近一个月最大回撤，非负百分数原值。
	pub month: Option<f64>,
	/// 近三个月最大回撤，非负百分数原值。
	pub tmonth: Option<f64>,
	/// 近半年最大回撤，非负百分数原值。
	pub hyear: Option<f64>,
	/// 近一年最大回撤，非负百分数原值。
	pub year: Option<f64>,
	/// 近两年最大回撤，非负百分数原值。
	pub twoyear: Option<f64>,
	/// 近三年最大回撤，非负百分数原值。
	pub tyear: Option<f64>,
	/// 近五年最大回撤，非负百分数原值。
	pub fyear: Option<f64>,
	/// 今年以来最大回撤，非负百分数原值。
	pub nowyear: Option<f64>,
	/// 成立以来最大回撤，非负百分数原值。
	pub now: Option<f64>,
}

/// [QDII 额度汇总](https://fuyao.aicubes.cn/docs/api-reference/fund-quota/#qdii额度汇总)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundQuotaSummaryRequest {
	/// 分类数组的 JSON 字符串，例如 `["nazhi100"]`。支持 `nazhi100`、`meigukeji`、`biaopu`、`yatai` 和 `ouzhou`。
	pub tab: String,
}

/// [QDII 额度汇总](https://fuyao.aicubes.cn/docs/api-reference/fund-quota/#qdii额度汇总)的响应数据。
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct FundQuotaSummaryResponse {
	/// 各分类的 QDII 额度汇总。
	pub item: Vec<FundQuotaSummaryItem>,
}

/// QDII 额度汇总的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundQuotaSummaryItem {
	/// 分类名称。
	pub name: String,
	/// 无额度限制的基金数，保留上游字符串。
	pub unlimited: String,
	/// 限额合计，保留上游字符串。
	pub total_limit: String,
	/// 基金总数，保留上游字符串。
	pub total: String,
	/// 可购基金数，保留上游字符串。
	pub buy: String,
}

/// [QDII 额度列表](https://fuyao.aicubes.cn/docs/api-reference/fund-quota/#qdii额度列表)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundQuotaListRequest {
	/// 分类数组的 JSON 字符串，例如 `["remen"]`。支持 `remen`、`meiguo`、`yatai` 和 `ouzhou`。
	pub tab: String,
	/// 可购状态过滤，省略时服务端不会向上游传入默认值。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub buy: Option<bool>,
}

/// [QDII 额度列表](https://fuyao.aicubes.cn/docs/api-reference/fund-quota/#qdii额度列表)的响应数据。
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct FundQuotaListResponse {
	/// 各分类的 QDII 额度列表。
	pub item: Vec<FundQuotaListItem>,
}

/// QDII 额度列表的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundQuotaListItem {
	/// 分类名称。
	pub name: String,
	/// 当前分类的子分类。
	pub sub_tab: Vec<FundQuotaListSubTab>,
}

/// QDII 额度列表的一个子分类。
#[derive(Debug, Deserialize)]
pub struct FundQuotaListSubTab {
	/// 子分类名称。
	pub name: String,
	/// 当前子分类下的基金列表。
	pub fund_list: Vec<FundQuotaListFund>,
}

/// QDII 额度列表中单只基金的额度信息。
#[derive(Debug, Deserialize)]
pub struct FundQuotaListFund {
	/// 带市场后缀的完整基金代码。
	pub thscode: String,
	/// 基金名称。
	pub fund_name: String,
	/// 基金额度，`null` 表示无限额。
	pub quota: Option<String>,
	/// 近一年收益率，保留上游字符串。
	pub year: Option<String>,
	/// 共享该基金额度的份额类别。
	pub classify: Option<Vec<String>>,
}

/// [基金在线回测](https://fuyao.aicubes.cn/docs/api-reference/fund-backtest/#基金在线回测)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundBacktestResultRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
	/// 买入条件的 JSON 字符串，顶层为对象或数组。
	pub buy_conditions: String,
	/// 卖出条件的 JSON 字符串，顶层为对象或数组。
	pub sell_conditions: String,
	/// 上游接受的买入频率，例如 `WEEKLY`。
	pub buy_frequency_type: String,
	/// 最大买入次数。
	pub max_buy_times: u32,
	/// 每次买入金额。
	pub per_buy_amount: f64,
}

/// [基金在线回测](https://fuyao.aicubes.cn/docs/api-reference/fund-backtest/#基金在线回测)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundBacktestResultResponse {
	/// 回测开始日期。
	pub start_date: String,
	/// 回测结束日期。
	pub end_date: String,
	/// 回测收益与风险指标。
	pub metrics: FundBacktestResultMetrics,
	/// 交易总次数。
	pub trade_count: i64,
	/// 回测交易记录。
	pub trades: Vec<FundBacktestResultTrade>,
	/// 收益曲线点集合，保留上游数组或对象结构。
	pub curve_points: Value,
}

/// 基金回测的收益与风险指标。
#[derive(Debug, Deserialize)]
pub struct FundBacktestResultMetrics {
	/// 策略收益。
	pub strategy_return: f64,
	/// 基金收益。
	pub fund_return: f64,
	/// 策略相对基金的超额收益。
	pub excess_return: f64,
	/// 回测交易的胜率。
	pub win_rate: f64,
	/// 回测区间内的最大回撤。
	pub max_drawdown: f64,
}

/// 基金回测中的一笔交易。
#[derive(Debug, Deserialize)]
pub struct FundBacktestResultTrade {
	/// 交易日期。
	pub trade_date: String,
	/// 交易类型，例如 `BUY`。
	#[serde(rename = "type")]
	pub trade_type: String,
	/// 交易价格。
	pub price: f64,
	/// 交易金额。
	pub amount: f64,
	/// 交易份额。
	pub shares: f64,
	/// 本笔交易收益。
	pub profit: Option<f64>,
}

/// [基金回测可用指标](https://fuyao.aicubes.cn/docs/api-reference/fund-backtest/#基金回测可用指标)的空请求。
#[derive(Debug, Default, Serialize)]
pub struct FundBacktestIndicatorsRequest {}

/// [基金回测可用指标](https://fuyao.aicubes.cn/docs/api-reference/fund-backtest/#基金回测可用指标)的响应数据。
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct FundBacktestIndicatorsResponse {
	/// 回测可用指标列表。
	pub item: Vec<FundBacktestIndicatorsItem>,
}

/// 基金回测可用指标的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundBacktestIndicatorsItem {
	/// 指标标识。
	pub id: i64,
	/// 指标名称。
	pub indicator_name: String,
	/// 指标编码。
	pub indicator_code: String,
	/// 上游定义的指标类型码。
	#[serde(rename = "type")]
	pub indicator_type: i64,
	/// 上游定义的指标值类型码。
	pub value_kind: i64,
	/// 上游支持的条件操作符。
	pub support_operation: String,
	/// 指标单位。
	pub unit: Option<String>,
	/// 指标说明。
	pub description: Option<String>,
	/// 上游定义的状态规则。
	pub state_rules: Option<String>,
	/// 上游记录创建时间，格式为 ISO 本地日期时间。
	pub create_time: String,
	/// 上游记录更新时间，格式为 ISO 本地日期时间。
	pub update_time: String,
}

/// [基金公司详情](https://fuyao.aicubes.cn/docs/api-reference/fund-company/)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundCompaniesDetailRequest {
	/// 基金公司 ID，可通过基金基本资料中的 `company_id` 获取。
	pub company_id: String,
}

/// [基金公司详情](https://fuyao.aicubes.cn/docs/api-reference/fund-company/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundCompaniesDetailResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 匹配的基金公司详情。
	pub item: Vec<FundCompaniesDetailItem>,
}

/// 基金公司详情的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundCompaniesDetailItem {
	/// 基金公司 ID。
	pub company_id: String,
	/// 基金公司名称。
	pub company_name: String,
	/// 基金公司类型。
	pub company_type: String,
	/// 基金公司成立日期，单位为 Unix 毫秒。
	pub established_date_ms: i64,
	/// 旗下基金数量。
	pub fund_count: i64,
	/// 基金公司管理规模。
	pub scale: f64,
}

/// [基金分红记录](https://fuyao.aicubes.cn/docs/api-reference/fund-corporate-actions/)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundCorporateActionsDividendsRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
}

/// [基金分红记录](https://fuyao.aicubes.cn/docs/api-reference/fund-corporate-actions/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundCorporateActionsDividendsResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 返回的分红记录总数。
	pub dividend_count: i64,
	/// 服务端返回的累计分红汇总值。
	pub dividend_total: f64,
	/// 基金历次分红明细。
	pub item: Vec<FundCorporateActionsDividendsItem>,
}

/// 基金分红记录的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundCorporateActionsDividendsItem {
	/// 每 10 份基金的税前现金分红。
	pub per_ten_cash_before_tax: f64,
	/// 每 10 份基金的税后现金分红。
	pub per_ten_cash_after_tax: f64,
	/// 分红进度。
	pub progress: String,
	/// 公告发布日期，单位为 Unix 毫秒。
	pub publish_date_ms: i64,
	/// 权益登记日，单位为 Unix 毫秒。
	pub registration_date_ms: i64,
	/// 除息日，单位为 Unix 毫秒。
	pub ex_dividend_date_ms: i64,
	/// 派息日，单位为 Unix 毫秒。
	pub payment_date_ms: i64,
	/// 红利再投资日，单位为 Unix 毫秒。
	pub reinvestment_date_ms: i64,
	/// 收益基准日，单位为 Unix 毫秒。
	pub profit_base_date_ms: i64,
	/// 上游返回的分红相关日期，单位为 Unix 毫秒。
	pub in_dividend_date_ms: i64,
}

/// [基金诊断详情](https://fuyao.aicubes.cn/docs/api-reference/fund-diagnostics/)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundDiagnosticsDetailRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
}

/// [基金诊断详情](https://fuyao.aicubes.cn/docs/api-reference/fund-diagnostics/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundDiagnosticsDetailResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 基金诊断详情。
	pub item: Vec<FundDiagnosticsDetailItem>,
}

/// 基金诊断详情的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundDiagnosticsDetailItem {
	/// 带市场后缀的完整基金代码。
	pub thscode: String,
	/// 基金纯代码。
	pub ticker: String,
	/// 基金类型。
	pub fund_type: String,
	/// 同类基金的比较分组代码。
	pub peer_code: String,
	/// 本基金的诊断维度，保留上游对象结构。
	pub dimensions: Map<String, Value>,
	/// 同类基金的诊断维度，保留上游对象结构。
	pub peer_dimensions: Map<String, Value>,
	/// 诊断概率数据，保留上游对象结构。
	pub probabilities: Map<String, Value>,
	/// 诊断区间数据，保留上游对象结构。
	pub ranges: Map<String, Value>,
	/// 本基金的韧性数据，保留上游对象结构。
	pub resilience: Map<String, Value>,
	/// 同类基金的韧性数据，保留上游对象结构。
	pub peer_resilience: Map<String, Value>,
}

/// [基金前十大持有人](https://fuyao.aicubes.cn/docs/api-reference/fund-holders/#基金前十大持有人)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundHoldersTopRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
	/// 返回条数上限，最大为 10。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u8>,
}

/// [基金前十大持有人](https://fuyao.aicubes.cn/docs/api-reference/fund-holders/#基金前十大持有人)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundHoldersTopResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 服务端实际采用的条数上限。
	pub limit: i64,
	/// 基金前十大持有人明细。
	pub item: Vec<FundHoldersTopItem>,
}

/// 基金前十大持有人的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundHoldersTopItem {
	/// 基金持有人 ID。
	pub holder_id: String,
	/// 持有人代码。
	pub holder_code: String,
	/// 持有人名称。
	pub holder_name: String,
	/// 持有人类型。
	pub holder_type: String,
	/// 持有人排名。
	pub rank: i64,
	/// 持有份额。
	pub hold_share: f64,
	/// 持有比例，百分数原值。
	pub hold_rate_pct: f64,
	/// 报告日期，单位为 Unix 毫秒。
	pub report_date_ms: i64,
	/// 发布日期，单位为 Unix 毫秒。
	pub publish_date_ms: i64,
}

/// [基金资讯列表](https://fuyao.aicubes.cn/docs/api-reference/fund-news/)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundNewsArticleListRequest {
	/// 带市场后缀的完整基金代码，例如 `510300.SH`。
	pub thscode: String,
	/// 每页返回条数，省略时使用服务端默认值。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u32>,
	/// 不透明的分页游标，继续翻页时原样传入上一页返回的 `offset`。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<String>,
}

/// [基金资讯列表](https://fuyao.aicubes.cn/docs/api-reference/fund-news/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundNewsArticleListResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 本页返回条数上限。
	pub limit: i64,
	/// 下一页游标，继续翻页时原样回传。
	pub offset: Option<String>,
	/// 是否还有下一页。
	pub has_more: bool,
	/// 当前页的基金资讯明细。
	pub item: Vec<FundNewsArticleListItem>,
}

/// 基金资讯列表的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundNewsArticleListItem {
	/// 基金资讯 ID。
	pub id: String,
	/// 资讯内容类型。
	pub content_type: String,
	/// 标题。
	pub title: String,
	/// 摘要。
	pub summary: String,
	/// 内容来源。
	pub source: String,
	/// 作者。
	pub author: String,
	/// 资讯链接。
	pub url: Option<String>,
	/// 配图链接。
	pub image_url: Option<String>,
	/// 发布时间，单位为 Unix 毫秒。
	pub publish_time_ms: i64,
	/// 是否置顶。
	pub top: bool,
}

/// 基金募集列表支持的募集状态。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FundOfferingsSubscribe {
	/// 当前正在募集。
	Active,
	/// 即将募集。
	Upcoming,
}

/// [基金募集列表](https://fuyao.aicubes.cn/docs/api-reference/fund-offerings/)的查询参数。
#[derive(Debug, Serialize)]
pub struct FundOfferingsListRequest {
	/// 要查询的募集状态。
	pub subscribe: FundOfferingsSubscribe,
}

/// [基金募集列表](https://fuyao.aicubes.cn/docs/api-reference/fund-offerings/)的响应数据。
#[derive(Debug, Deserialize)]
pub struct FundOfferingsListResponse {
	/// 响应时间，单位为 Unix 毫秒。
	pub timestamp: i64,
	/// 符合所选募集状态的基金。
	pub item: Vec<FundOfferingsListItem>,
}

/// 基金募集列表的一条记录。
#[derive(Debug, Deserialize)]
pub struct FundOfferingsListItem {
	/// 带市场后缀的完整基金代码。
	pub thscode: String,
	/// 基金纯代码。
	pub ticker: String,
	/// 募集开始时间，单位为 Unix 毫秒。
	pub subscription_start_ms: i64,
	/// 募集结束时间，单位为 Unix 毫秒。
	pub subscription_end_ms: i64,
}
#[cfg(test)]
mod tests {
	use super::{
		ASharePricesHistoricalRequest, ASharePricesHistoricalResponse, ASharePricesSnapshotRequest,
		DragonTigerBoardType, DragonTigerListRequest, DragonTigerListResponse,
		FinancialIndicatorsResponse, FinancialPeriod, FinancialStatementsRequest,
		FinancialStatementsResponse, FundPerformanceDrawdownsResponse,
		FundPerformanceNavSnapshotResponse, FundQuotaListResponse, IncomeStatementItem,
		IndexPricesHistoricalResponse, LimitUpLadderResponse, LimitUpPoolRequest, LimitUpSortField,
		MarketDumpDownloadUrlResponse, PriceAdjust, PriceInterval, PricesSnapshotResponse,
		SortDirection, ThsIndexListRequest, ThsIndexTag, TickerAssetType, TickerListRequest,
		TickerSearchRequest, TickerSearchResponse, TradingDaysResponse,
	};

	#[test]
	fn serializes_only_required_search_parameters() {
		let request = TickerSearchRequest::new("中国平安");

		assert_eq!(
			serde_urlencoded::to_string(request).unwrap(),
			"q=%E4%B8%AD%E5%9B%BD%E5%B9%B3%E5%AE%89"
		);
	}

	#[test]
	fn serializes_optional_search_parameters() {
		let request = TickerSearchRequest {
			q: "000001".to_string(),
			asset_type: Some(TickerAssetType::AShareIndex),
			limit: Some(50),
		};

		assert_eq!(
			serde_urlencoded::to_string(request).unwrap(),
			"q=000001&asset_type=a-share-index&limit=50"
		);
	}

	#[test]
	fn serializes_all_ticker_asset_types_for_single_and_multi_type_filters() {
		let types = [
			(TickerAssetType::AShare, "a-share"),
			(TickerAssetType::AShareIndex, "a-share-index"),
			(TickerAssetType::FundOtc, "fund-otc"),
			(TickerAssetType::FundEtf, "fund-etf"),
			(TickerAssetType::FundLof, "fund-lof"),
			(TickerAssetType::FundReits, "fund-reits"),
			(TickerAssetType::Forex, "forex"),
			(TickerAssetType::Futures, "futures"),
			(TickerAssetType::FuturesCommodityIndex, "futures-commodity-index"),
			(TickerAssetType::Options, "options"),
		];
		for (asset_type, name) in types {
			assert_eq!(asset_type.as_str(), name);
			let serialized = serde_json::to_string(&asset_type).unwrap();
			assert_eq!(serialized, format!("\"{name}\""));
			assert_eq!(serde_json::from_str::<TickerAssetType>(&serialized).unwrap(), asset_type);
		}
		assert_eq!(serde_urlencoded::to_string(super::TickerListQuery::default()).unwrap(), "");
	}

	#[test]
	fn serializes_fund_requests() {
		let snapshot = super::FundMarketSnapshotRequest { thscode: "510300.SH,161725.SZ".into() };
		assert_eq!(serde_urlencoded::to_string(snapshot).unwrap(), "thscode=510300.SH%2C161725.SZ");

		let nav = super::FundPerformanceNavRequest {
			fund_type: super::FundType::Exchange,
			thscode: "510300.SH".to_string(),
			range: None,
			nav_type: Some(super::FundNavType::Both),
		};
		assert_eq!(
			serde_urlencoded::to_string(nav).unwrap(),
			"fund_type=exchange&thscode=510300.SH&nav_type=unit%2Cadj"
		);

		let historical = super::FundMarketHistoricalRequest {
			thscode: "510300.SH".to_string(),
			interval: Some(PriceInterval::Day1),
			start: 1_626_451_200_000,
			end: 1_784_217_600_000,
		};
		assert_eq!(
			serde_urlencoded::to_string(historical).unwrap(),
			"thscode=510300.SH&interval=1d&start=1626451200000&end=1784217600000"
		);
	}

	#[test]
	fn deserializes_fund_responses() {
		let holders: super::FundHoldersDetailResponse = serde_json::from_str(
			r#"{
				"timestamp": 1767110400000,
				"item": [{
					"merge_scope": "merged",
					"report_date_ms": 1609344000000,
					"ins_position": 0.18,
					"holder_amount": 7058156,
					"avg_holder_share": 4819.42,
					"psnl_rate": 99.82,
					"mgmt_staff_hold_rate": 0.0062
				}]
			}"#,
		)
		.unwrap();
		assert_eq!(holders.item[0].holder_amount, 7_058_156);

		let profile: super::FundProfileDetailResponse = serde_json::from_str(
			r#"{
				"timestamp": 1784210313786,
				"item": [{
					"thscode": "025480.OF",
					"ticker": "025480",
					"fund_name": "沪深300A",
					"estab_date": null,
					"mgmt_name": null,
					"manager_name": null
				}]
			}"#,
		)
		.unwrap();
		assert_eq!(profile.item[0].fund_name.as_deref(), Some("沪深300A"));
		assert_eq!(profile.item[0].estab_date, None);

		let holdings: super::FundPortfolioHoldingsResponse = serde_json::from_str(
			r#"{"timestamp":0,"item":[{
				"thscode":"300750.SZ","ticker":"300750","stock_name":"宁德时代","hold_ratio":4.67
			}]}"#,
		)
		.unwrap();
		assert_eq!(holdings.item[0].stock_name, "宁德时代");

		let snapshot: super::FundMarketSnapshotResponse = serde_json::from_str(
			r#"{"timestamp":1784210584000,"item":[{
				"thscode":"510300.SH","ticker":"510300","last_price":4.753,"open_price":4.775,
				"high_price":4.825,"low_price":4.724,"prev_price":4.838,
				"price_change_ratio_pct":-1.756924,"price_change":-0.085,
				"price_amplitude_ratio_pct":2.08764,"volume":1657822800,"turnover":7909234100,
				"turnover_ratio_pct":9.012068
			}]}"#,
		)
		.unwrap();
		assert_eq!(snapshot.item[0].turnover_ratio_pct, 9.012068);

		let historical: super::FundMarketHistoricalResponse = serde_json::from_str(
			r#"{"timestamp":1784131200000,"thscode":"510300.SH","interval":"1d","adjust":null,"item":[{
				"date_ms":1626624000000,"open_price":4.728,"high_price":4.769,"low_price":4.687,
				"close_price":4.759,"volume":332046160,"turnover":1709347700
			}]}"#,
		)
		.unwrap();
		assert_eq!(historical.adjust, None);

		let nav: super::FundPerformanceNavResponse = serde_json::from_str(
			r#"{"timestamp":1784131200000,"item":[{"nav_date":1752595200000,"unit_nav":4.0713}]}"#,
		)
		.unwrap();
		assert_eq!(nav.item[0].adj_nav, None);

		let returns: super::FundPerformanceReturnsResponse = serde_json::from_str(
			r#"{"timestamp":0,"item":[{"return_month":-3.33,"return_year":19.66}]}"#,
		)
		.unwrap();
		assert_eq!(returns.item[0].return_tmonth, None);
	}

	#[test]
	fn deserializes_all_ticker_fields() {
		let response: TickerSearchResponse = serde_json::from_str(
			r#"{
				"timestamp": 1716105600000,
				"item": [{
					"thscode": "000001.SH",
					"ticker": "000001",
					"name": "上证指数",
					"exchange": null,
					"asset_type": "a-share-index",
					"currency": "CNY"
				}]
			}"#,
		)
		.unwrap();

		let item = &response.item[0];
		assert_eq!(response.timestamp, 1_716_105_600_000);
		assert_eq!(item.thscode, "000001.SH");
		assert_eq!(item.exchange, None);
		assert_eq!(item.asset_type, TickerAssetType::AShareIndex);
	}

	#[test]
	fn serializes_documented_enum_values() {
		let historical = ASharePricesHistoricalRequest {
			thscode: "600519.SH".to_string(),
			interval: PriceInterval::Day1,
			start: 1_716_105_600_000,
			end: 1_747_648_000_000,
			adjust: Some(PriceAdjust::Forward),
			offset: Some(20),
		};

		assert_eq!(
			serde_urlencoded::to_string(historical).unwrap(),
			"thscode=600519.SH&interval=1d&start=1716105600000&end=1747648000000&adjust=forward&offset=20"
		);

		let index_list = ThsIndexListRequest { tag: Some(ThsIndexTag::CnConcept) };
		assert_eq!(serde_urlencoded::to_string(index_list).unwrap(), "tag=cn_concept");
	}

	#[test]
	fn deserializes_nullable_financial_indicator_values() {
		let response: FinancialIndicatorsResponse = serde_json::from_str(
			r#"{
				"thscode": "300033.SZ",
				"report": "2025-1",
				"abilities": [{
					"ability": "profitability",
					"indicators": [{
						"index_id": "earned_interest_multiple",
						"value": null
					}]
				}]
			}"#,
		)
		.unwrap();

		assert_eq!(response.abilities[0].ability, "profitability");
		assert_eq!(response.abilities[0].indicators[0].value, None);
	}

	#[test]
	fn serializes_pagination_financial_and_special_data_parameters() {
		let ticker_list = TickerListRequest {
			asset_type: Some(TickerAssetType::AShare),
			limit: Some(1_000),
			offset: Some(2_000),
		};
		assert_eq!(
			serde_urlencoded::to_string(ticker_list).unwrap(),
			"asset_type=a-share&limit=1000&offset=2000"
		);

		let snapshot = ASharePricesSnapshotRequest {
			thscodes: Some("600519.SH,000001.SZ".to_string()),
			limit: Some(100),
			offset: Some(50),
		};
		assert_eq!(
			serde_urlencoded::to_string(snapshot).unwrap(),
			"thscodes=600519.SH%2C000001.SZ&limit=100&offset=50"
		);

		let financials = FinancialStatementsRequest {
			thscode: "600519.SH".to_string(),
			period: FinancialPeriod::Annual,
			limit: None,
			start: Some(1_577_808_000_000),
			end: Some(1_735_574_400_000),
		};
		assert_eq!(
			serde_urlencoded::to_string(financials).unwrap(),
			"thscode=600519.SH&period=annual&start=1577808000000&end=1735574400000"
		);

		let limit_up = LimitUpPoolRequest {
			date_ms: Some(1_748_102_400_000),
			page: Some(2),
			size: Some(100),
			sort_field: Some(LimitUpSortField::LimitUpTime),
			sort_dir: Some(SortDirection::Desc),
		};
		assert_eq!(
			serde_urlencoded::to_string(limit_up).unwrap(),
			"date_ms=1748102400000&page=2&size=100&sort_field=limit_up_time&sort_dir=desc"
		);

		let dragon_tiger = DragonTigerListRequest {
			board_type: Some(DragonTigerBoardType::HotMoney),
			date: Some("2026-07-01".to_string()),
		};
		assert_eq!(
			serde_urlencoded::to_string(dragon_tiger).unwrap(),
			"board_type=hot_money&date=2026-07-01"
		);
	}

	#[test]
	fn deserializes_price_and_market_dump_responses() {
		let snapshot: PricesSnapshotResponse = serde_json::from_str(
			r#"{
				"timestamp": null,
				"total": 1,
				"item": [{
					"thscode": "600519.SH",
					"ticker": "600519",
					"last_price": 1277.8,
					"price_change": 21.8,
					"price_change_ratio_pct": 1.735669,
					"open_price": 1252.08,
					"high_price": 1282,
					"low_price": 1250.21,
					"prev_price": 1256,
					"volume": 3098875,
					"turnover": 3937375200
				}]
			}"#,
		)
		.unwrap();
		assert_eq!(snapshot.timestamp, None);
		assert_eq!(snapshot.item[0].volume, 3_098_875.0);

		let historical: ASharePricesHistoricalResponse = serde_json::from_str(
			r#"{
				"timestamp": 1747584000000,
				"item": [{
					"date_ms": 1716134400000,
					"open_price": 1611.602,
					"high_price": 1626.602,
					"low_price": 1601.722,
					"close_price": 1602.612,
					"volume": 3142572,
					"turnover": 5401389334.87
				}]
			}"#,
		)
		.unwrap();
		assert_eq!(historical.item[0].date_ms, 1_716_134_400_000);

		let download: MarketDumpDownloadUrlResponse = serde_json::from_str(
			r#"{
				"presigned_url": "https://download.example/file.parquet",
				"presigned_url_expires_at": "2026-07-17T10:29:57.827304315+08:00",
				"expires_in_seconds": 300
			}"#,
		)
		.unwrap();
		assert_eq!(download.presigned_url, "https://download.example/file.parquet");
		assert_eq!(download.presigned_url_expires_at, "2026-07-17T10:29:57.827304315+08:00");
		assert_eq!(download.expires_in_seconds, 300);
	}

	#[test]
	fn deserializes_flattened_financial_statement_metadata_and_null_amounts() {
		let response: FinancialStatementsResponse<IncomeStatementItem> = serde_json::from_str(
			r#"{
				"timestamp": 1735574400000,
				"item": [{
					"thscode": "600519.SH",
					"ticker": "600519",
					"period": "annual",
					"fiscal_year": 2024,
					"fiscal_period": "FY",
					"report_date_ms": 1735574400000,
					"period_end_ms": 1735574400000,
					"currency": "CNY",
					"operating_income": 174144000000,
					"operating_costs": null,
					"operating_expenses": 50000000000,
					"sales_fee": 5000000000,
					"manage_fee": 9000000000,
					"research_and_development_expenses": 150000000,
					"operating_profit": 124000000000,
					"interest_expenses": 0,
					"profit_total": 124000000000,
					"income_tax_expense": 31000000000,
					"net_profit": 93000000000,
					"parent_holder_net_profit": 86000000000,
					"basic_eps": 68.5
				}]
			}"#,
		)
		.unwrap();

		let item = &response.item[0];
		assert_eq!(item.metadata.fiscal_period, "FY");
		assert_eq!(item.metadata.period, FinancialPeriod::Annual);
		assert_eq!(item.operating_costs, None);
		assert_eq!(item.basic_eps, Some(68.5));
	}

	#[test]
	fn deserializes_index_calendar_and_special_data_responses() {
		let index: IndexPricesHistoricalResponse = serde_json::from_str(
			r#"{
				"timestamp": 1747584000000,
				"adjust": null,
				"item": [{
					"date_ms": 1716134400000,
					"open_price": 3108.22,
					"high_price": 3125.74,
					"low_price": 3101.15,
					"close_price": 3120.68,
					"volume": 281000000,
					"turnover": 360000000000
				}]
			}"#,
		)
		.unwrap();
		assert_eq!(index.adjust, None);
		assert_eq!(index.item[0].close_price, 3120.68);

		let calendar: TradingDaysResponse = serde_json::from_str(
			r#"{"timestamp":1748102400000,"item":[{"date_ms":1716566400000,"date":"20250525"}]}"#,
		)
		.unwrap();
		assert_eq!(calendar.item[0].date, "20250525");

		let ladder: LimitUpLadderResponse = serde_json::from_str(
			r#"{
				"timestamp": 1748102400000,
				"window": {
					"length": 30,
					"date_list": ["20250620"],
					"board_caps": {
						"two_board": 4,
						"three_board": 4,
						"four_board": 4,
						"five_board": 4,
						"six_board": 4,
						"seven_over": 4
					}
				},
				"item": [{
					"date": "20250620",
					"boards": {
						"two_board": [{
							"thscode": "603986.SH",
							"ticker": "603986",
							"name": "兆易创新",
							"board_num": 2,
							"seal_nextday": null,
							"sign_level": 1
						}],
						"three_board": [],
						"four_board": [],
						"five_board": [],
						"six_board": [],
						"seven_over": []
					}
				}]
			}"#,
		)
		.unwrap();
		assert_eq!(ladder.item[0].boards.two_board[0].seal_nextday, None);

		let dragon_tiger: DragonTigerListResponse = serde_json::from_str(
			r#"{
				"timestamp": 1782921600000,
				"board_type": "all",
				"trade_date": "2026-07-01",
				"count": 1,
				"stock_count": 1,
				"stock_items": [{
					"thscode": "002407.SZ",
					"ticker": "002407",
					"name": "多氟多",
					"change": 0.09994,
					"net_value": 1786253128.23,
					"net_rate": 0.11901893,
					"hot_rank": 2,
					"buy_value": 2674755016.05,
					"sell_value": 888501887.82,
					"limit_reason": "半导体",
					"range_days": 3
				}],
				"hot_money_items": []
			}"#,
		)
		.unwrap();
		assert!(dragon_tiger.stock_items[0].concept_list.is_empty());
		assert_eq!(dragon_tiger.stock_items[0].org_net_value, None);
	}

	#[test]
	fn decodes_qdii_quota_array_with_unlimited_fund() {
		let response: FundQuotaListResponse = serde_json::from_value(serde_json::json!([{
			"name": "remen",
			"sub_tab": [{
				"name": "all",
				"fund_list": [{
					"thscode": "000001.OF",
					"fund_name": "示例基金",
					"quota": null,
					"year": "0.00",
					"classify": null
				}]
			}]
		}]))
		.unwrap();
		let fund = &response.item[0].sub_tab[0].fund_list[0];
		assert_eq!(fund.quota, None);
		assert_eq!(fund.year.as_deref(), Some("0.00"));
		assert_eq!(fund.classify, None);
	}

	#[test]
	fn distinguishes_omitted_nav_and_drawdown_values_from_zero() {
		let snapshot: FundPerformanceNavSnapshotResponse =
			serde_json::from_value(serde_json::json!({
				"item": [{"thscode": "000001.OF", "unit_nav": 1.25}]
			}))
			.unwrap();
		assert_eq!(snapshot.item[0].unit_nav, Some(1.25));
		assert_eq!(snapshot.item[0].adj_nav, None);

		let drawdowns: FundPerformanceDrawdownsResponse =
			serde_json::from_value(serde_json::json!({
				"timestamp": 1_786_690_800_000_i64,
				"item": [{"thscode": "000001.OF", "ticker": "000001", "year": 0}]
			}))
			.unwrap();
		assert_eq!(drawdowns.item[0].year, Some(0.0));
		assert_eq!(drawdowns.item[0].month, None);
	}
}

/// 期货品种列表响应。
///
/// 对应 GET /api/futures/varieties/list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-varieties/)。
#[derive(Debug, Deserialize)]
pub struct FuturesVarietiesListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货品种列表。
	#[serde(default)]
	pub item: Vec<FuturesVarietiesListItem>,
}

/// 期货品种列表中的品种及交易属性。
#[derive(Debug, Deserialize)]
pub struct FuturesVarietiesListItem {
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 行情代码。
	pub quote_code: Option<String>,
	/// 品种名称。
	pub name: Option<String>,
	/// 交易所代码。
	pub exchange_code: Option<String>,
	/// 交易所名称。
	pub exchange_name: Option<String>,
	/// 是否包含夜盘。
	pub has_night_session: Option<bool>,
	/// 保证金率。
	pub margin_rate: Option<f64>,
	/// 资金流原值。
	pub capital_flow: Option<f64>,
	/// 多空比。
	pub long_short_ratio: Option<f64>,
	/// 品种交易单位数量。
	pub trade_amount: Option<f64>,
	/// 价格系数。
	pub price_coefficient: Option<f64>,
	/// 价格单位。
	pub price_unit: Option<String>,
	/// 交易单位。
	pub trade_unit: Option<String>,
	/// 最小变动价位。
	pub tick_size: Option<f64>,
	/// 合约乘数。
	pub contract_multiplier: Option<f64>,
	/// 主力合约完整同花顺代码。
	pub main_contract_thscode: Option<String>,
	/// 交易手续费。
	pub transaction_fee: Option<f64>,
	/// 交易手续费率。
	pub transaction_fee_rate: Option<f64>,
	/// 交易时段列表。
	#[serde(default)]
	pub trade_sessions: Vec<FuturesVarietiesListTradeSession>,
}

/// 期货品种资料中的交易时段。
#[derive(Debug, Deserialize)]
pub struct FuturesVarietiesListTradeSession {
	/// 时段开始时间，保留来源字符串格式。
	pub start_time: Option<String>,
	/// 时段结束时间，保留来源字符串格式。
	pub end_time: Option<String>,
	/// 时段类型。
	pub session_type: Option<String>,
}

/// 期货品种板块列表响应。
///
/// 对应 GET /api/futures/variety-plates/list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-variety-plates/)。
#[derive(Debug, Deserialize)]
pub struct FuturesVarietyPlatesListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 品种板块列表。
	#[serde(default)]
	pub item: Vec<FuturesVarietyPlatesListItem>,
}

/// 期货品种板块列表中的板块映射。
#[derive(Debug, Deserialize)]
pub struct FuturesVarietyPlatesListItem {
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 品种名称。
	pub name: Option<String>,
	/// 板块层级。
	pub plate_level: Option<i64>,
	/// 板块名称。
	pub plate_name: Option<String>,
}

/// 期货主连资料列表响应。
///
/// 对应 GET /api/futures/contracts/main-continuous-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-contracts-extended/#futures-main-continuous)。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsMainContinuousListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货主连资料列表。
	#[serde(default)]
	pub item: Vec<FuturesContractsMainContinuousListItem>,
}

/// 期货主连的基础资料。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsMainContinuousListItem {
	/// 主连完整同花顺代码。
	pub thscode: Option<String>,
	/// 主连纯代码。
	pub ticker: Option<String>,
	/// 主连名称。
	pub name: Option<String>,
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 品种名称。
	pub variety_name: Option<String>,
	/// 交易所代码。
	pub exchange_code: Option<String>,
	/// 分时访问次数。
	pub minute_visit_count: Option<i64>,
	/// K 线访问次数。
	pub kline_visit_count: Option<i64>,
	/// 统计日期。
	pub statistics_date: Option<String>,
}

/// 期货主力合约列表响应。
///
/// 对应 GET /api/futures/contracts/main-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-contracts-extended/#futures-main-contracts)。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsMainListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货主力合约列表。
	#[serde(default)]
	pub item: Vec<FuturesContractsMainListItem>,
}

/// 期货主力合约资料。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsMainListItem {
	/// 合约完整同花顺代码。
	pub thscode: Option<String>,
	/// 合约纯代码。
	pub ticker: Option<String>,
	/// 合约名称。
	pub name: Option<String>,
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 品种名称。
	pub variety_name: Option<String>,
	/// 交易所代码。
	pub exchange_code: Option<String>,
	/// 合约上市日期。
	pub list_date: Option<String>,
	/// 合约上市结束日期。
	pub end_date: Option<String>,
	/// 最后交易日。
	pub last_trade_date: Option<String>,
	/// 最后交割日。
	pub last_delivery_date: Option<String>,
	/// 保证金率。
	pub margin_rate: Option<f64>,
	/// 交易手续费。
	pub transaction_fee: Option<f64>,
	/// 交易手续费率。
	pub transaction_fee_rate: Option<f64>,
}

/// 期货次主力合约列表响应。
///
/// 对应 GET /api/futures/contracts/secondary-main-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-contracts-extended/#futures-secondary-main-contracts)。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsSecondaryMainListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货次主力合约列表。
	#[serde(default)]
	pub item: Vec<FuturesContractsSecondaryMainListItem>,
}

/// 期货次主力合约资料。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsSecondaryMainListItem {
	/// 合约完整同花顺代码。
	pub thscode: Option<String>,
	/// 合约纯代码。
	pub ticker: Option<String>,
	/// 合约名称。
	pub name: Option<String>,
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 品种名称。
	pub variety_name: Option<String>,
	/// 交易所代码。
	pub exchange_code: Option<String>,
	/// 合约上市日期。
	pub list_date: Option<String>,
	/// 合约上市结束日期。
	pub end_date: Option<String>,
	/// 最后交易日。
	pub last_trade_date: Option<String>,
	/// 最后交割日。
	pub last_delivery_date: Option<String>,
	/// 保证金率。
	pub margin_rate: Option<f64>,
	/// 交易手续费。
	pub transaction_fee: Option<f64>,
	/// 交易手续费率。
	pub transaction_fee_rate: Option<f64>,
}

/// 期货商品指数合约列表响应。
///
/// 对应 GET /api/futures/contracts/commodity-index-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-contracts-extended/#futures-commodity-indexes)。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsCommodityIndexListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 商品指数合约列表。
	#[serde(default)]
	pub item: Vec<FuturesContractsCommodityIndexListItem>,
}

/// 期货商品指数合约的基础资料。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsCommodityIndexListItem {
	/// 商品指数完整同花顺代码。
	pub thscode: Option<String>,
	/// 商品指数纯代码。
	pub ticker: Option<String>,
	/// 商品指数名称。
	pub name: Option<String>,
	/// 上市日期。
	pub list_date: Option<String>,
	/// 合约上市结束日期。
	pub end_date: Option<String>,
}

/// 期货合约详情请求参数。
///
/// 对应 GET /api/futures/contracts/detail。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-reference/#contracts-detail)。
#[derive(Debug, Serialize)]
pub struct FuturesContractsDetailRequest {
	/// 期货合约完整同花顺代码。
	pub thscode: String,
}

/// 期货合约详情响应。
///
/// 对应 GET /api/futures/contracts/detail。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsDetailResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 合约完整同花顺代码。
	pub thscode: Option<String>,
	/// 合约纯代码。
	pub ticker: Option<String>,
	/// 合约名称。
	pub name: Option<String>,
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 品种名称。
	pub variety_name: Option<String>,
	/// 交易所代码。
	pub exchange_code: Option<String>,
	/// 合约上市日期。
	pub list_date: Option<String>,
	/// 合约上市结束日期。
	pub end_date: Option<String>,
	/// 最后交易日。
	pub last_trade_date: Option<String>,
	/// 最后交割日。
	pub last_delivery_date: Option<String>,
}

/// 期货合约目录分页请求参数。
///
/// 对应 GET /api/futures/contracts/list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-reference/#contracts-list)。
#[derive(Debug, Serialize)]
pub struct FuturesContractsListRequest {
	/// 单页条数，省略时服务端默认 100，范围为 1 至 1000。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u16>,
	/// 分页偏移量，省略时服务端默认 0。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<u64>,
}

/// 期货合约目录分页响应。
///
/// 对应 GET /api/futures/contracts/list。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 合约总数。
	pub total: i64,
	/// 当前页合约资料。
	#[serde(default)]
	pub item: Vec<FuturesContractsListItem>,
}

/// 期货合约目录中的合约资料。
#[derive(Debug, Deserialize)]
pub struct FuturesContractsListItem {
	/// 合约完整同花顺代码。
	pub thscode: Option<String>,
	/// 合约纯代码。
	pub ticker: Option<String>,
	/// 合约名称。
	pub name: Option<String>,
	/// 交易所代码。
	pub exchange_code: Option<String>,
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 合约上市日期。
	pub list_date: Option<String>,
	/// 合约上市结束日期。
	pub end_date: Option<String>,
	/// 最后交易日。
	pub last_trade_date: Option<String>,
	/// 最后交割日。
	pub last_delivery_date: Option<String>,
}

/// 期货日线行情请求参数。
///
/// 对应 GET /api/futures/prices/daily。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-prices/#prices-daily)。
#[derive(Debug, Serialize)]
pub struct FuturesPricesDailyRequest {
	/// 期货合约或商品指数完整同花顺代码。
	pub thscode: String,
	/// 查询窗口起始 Unix 毫秒时间戳，须与 end 同时提供。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub start: Option<i64>,
	/// 查询窗口结束 Unix 毫秒时间戳，须与 start 同时提供且不早于 start。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub end: Option<i64>,
	/// K 线周期；端外仅支持 day_1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub time_period: Option<String>,
}

/// 期货日线行情响应。
///
/// 对应 GET /api/futures/prices/daily。
#[derive(Debug, Deserialize)]
pub struct FuturesPricesDailyResponse {
	/// 数据生成时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货合约或商品指数完整同花顺代码。
	pub thscode: String,
	/// 实际返回的 K 线周期。
	pub interval: String,
	/// 期货 K 线记录。
	#[serde(default)]
	pub item: Vec<FuturesPricesDailyItem>,
}

/// 期货日线行情中的一根 K 线。
#[derive(Debug, Deserialize)]
pub struct FuturesPricesDailyItem {
	/// K 线时间，Unix 毫秒时间戳。
	pub timestamp: Option<i64>,
	/// 开盘价。
	pub open_price: Option<f64>,
	/// 最高价。
	pub high_price: Option<f64>,
	/// 最低价。
	pub low_price: Option<f64>,
	/// 收盘价。
	pub close_price: Option<f64>,
	/// 成交量。
	pub volume: Option<f64>,
	/// 成交额。
	pub turnover: Option<f64>,
	/// 持仓量。
	pub open_interest: Option<f64>,
}

/// 期货分时行情请求参数。
///
/// 对应 GET /api/futures/prices/intraday。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-prices/#prices-intraday)。
#[derive(Debug, Serialize)]
pub struct FuturesPricesIntradayRequest {
	/// 期货合约或商品指数完整同花顺代码。
	pub thscode: String,
	/// 行情阶段，例如 pre_market、intraday 或 post_market。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub session: Option<String>,
	/// 交易日期；端外仅支持 0，历史日期格式为 yyyyMMdd。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub trade_date: Option<String>,
}

/// 期货分时行情响应。
///
/// 对应 GET /api/futures/prices/intraday。
#[derive(Debug, Deserialize)]
pub struct FuturesPricesIntradayResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货合约或商品指数完整同花顺代码。
	pub thscode: String,
	/// 交易日期，格式为 yyyy-MM-dd。
	pub date: String,
	/// 行情阶段。
	pub session: String,
	/// 分时数据点。
	#[serde(default)]
	pub item: Vec<FuturesPricesIntradayItem>,
}

/// 期货分时行情中的一个数据点。
#[derive(Debug, Deserialize)]
pub struct FuturesPricesIntradayItem {
	/// 分时点时间，Unix 毫秒时间戳。
	pub timestamp: Option<i64>,
	/// 分时价格。
	pub price: Option<f64>,
	/// 分时成交量。
	pub volume: Option<f64>,
	/// 分时成交额。
	pub turnover: Option<f64>,
}

/// 期货交易日程请求参数。
///
/// 对应 GET /api/futures/calendar/trading-schedule。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-calendar/)。
#[derive(Debug, Serialize)]
pub struct FuturesCalendarTradingScheduleRequest {
	/// 期货合约完整同花顺代码。
	pub thscode: String,
	/// 查询开始日期，格式为 yyyy-MM-dd。
	pub start_date: String,
	/// 查询结束日期，格式为 yyyy-MM-dd，且不早于 start_date。
	pub end_date: String,
}

/// 期货交易日程响应。
///
/// 对应 GET /api/futures/calendar/trading-schedule。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarTradingScheduleResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 查询的期货合约完整同花顺代码。
	pub thscode: String,
	/// 交易日程时区。
	pub timezone: String,
	/// 查询区间内的 ISO 交易日期。
	#[serde(default)]
	pub trade_dates: Vec<String>,
	/// 常规交易日程。
	#[serde(default)]
	pub regular_schedules: Vec<FuturesCalendarTradingScheduleRegular>,
	/// 特殊交易日程。
	#[serde(default)]
	pub special_schedules: Vec<FuturesCalendarTradingScheduleSpecial>,
	/// 夏令时区间。
	#[serde(default)]
	pub daylight_saving_periods: Vec<FuturesCalendarTradingScheduleDaylightSaving>,
}

/// 期货交易日程中的常规日程。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarTradingScheduleRegular {
	/// 日程生效开始日期。
	pub start_date: Option<String>,
	/// 日程生效结束日期。
	pub end_date: Option<String>,
	/// 常规交易时段。
	#[serde(default)]
	pub times: Vec<FuturesCalendarTradingScheduleRegularTime>,
}

/// 期货常规交易日程中的交易时段。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarTradingScheduleRegularTime {
	/// 时段开始时间，保留来源字符串格式。
	pub start_time: Option<String>,
	/// 时段结束时间，保留来源字符串格式。
	pub end_time: Option<String>,
	/// 时段偏移原值。
	pub offset: Option<i64>,
	/// 交易日跨日类型原值。
	pub trans_day_type: Option<String>,
	/// 时段类型原值。
	#[serde(rename = "type")]
	pub session_type: Option<String>,
}

/// 期货交易日程中的特殊日期安排。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarTradingScheduleSpecial {
	/// 特殊日程日期。
	pub date: Option<String>,
	/// 特殊日期对应的交易时段。
	#[serde(default)]
	pub times: Vec<FuturesCalendarTradingScheduleSpecialTime>,
}

/// 期货特殊交易日程中的交易时段。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarTradingScheduleSpecialTime {
	/// 时段开始时间，Unix 毫秒时间戳。
	pub start_time: Option<i64>,
	/// 时段结束时间，Unix 毫秒时间戳。
	pub end_time: Option<i64>,
	/// 时段类型原值。
	#[serde(rename = "type")]
	pub session_type: Option<String>,
}

/// 期货交易日程中的夏令时区间。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarTradingScheduleDaylightSaving {
	/// 夏令时区间开始原值。
	pub start: Option<String>,
	/// 夏令时区间结束原值。
	pub end: Option<String>,
	/// 夏令时偏移原值。
	pub offset: Option<String>,
}

/// 期货交易时间轴请求参数。
///
/// 对应 GET /api/futures/calendar/session-timeline。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-session-timeline/)。
#[derive(Debug, Serialize)]
pub struct FuturesCalendarSessionTimelineRequest {
	/// 期货合约完整同花顺代码。
	pub thscode: String,
}

/// 期货最近交易日时间轴响应。
///
/// 对应 GET /api/futures/calendar/session-timeline。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarSessionTimelineResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货合约完整同花顺代码。
	pub thscode: String,
	/// 最近交易日期，格式为 yyyy-MM-dd。
	pub trade_date: String,
	/// 时间轴时区。
	pub timezone: String,
	/// 按交易阶段组织的时间范围。
	#[serde(default)]
	pub trade_stages: Vec<FuturesCalendarSessionTimelineTradeStage>,
	/// 按交易所阶段组织的时间范围。
	#[serde(default)]
	pub exchange_sessions: Vec<FuturesCalendarSessionTimelineExchangeSession>,
}

/// 期货时间轴中的交易阶段。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarSessionTimelineTradeStage {
	/// 交易阶段标识。
	pub trade_period: Option<String>,
	/// 该交易阶段覆盖的时间范围。
	#[serde(default)]
	pub trade_ranges: Vec<FuturesCalendarSessionTimelineRange>,
}

/// 期货时间轴中的交易所阶段。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarSessionTimelineExchangeSession {
	/// 交易所阶段标识。
	pub trade_phase: Option<String>,
	/// 该交易所阶段覆盖的时间范围。
	#[serde(default)]
	pub phase_range: Vec<FuturesCalendarSessionTimelineRange>,
}

/// 期货时间轴中的一个时间范围。
#[derive(Debug, Deserialize)]
pub struct FuturesCalendarSessionTimelineRange {
	/// 范围开始时间，Unix 毫秒时间戳。
	pub begin_time: Option<i64>,
	/// 范围结束时间，Unix 毫秒时间戳。
	pub end_time: Option<i64>,
}

/// 期货主连最新基差响应。
///
/// 对应 GET /api/futures/basis/main-continuous-latest。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-basis/#basis-main-continuous-latest)。
#[derive(Debug, Deserialize)]
pub struct FuturesBasisMainContinuousLatestResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 主连最新基差列表。
	#[serde(default)]
	pub item: Vec<FuturesBasisMainContinuousLatestItem>,
}

/// 单条期货主连最新基差。
#[derive(Debug, Deserialize)]
pub struct FuturesBasisMainContinuousLatestItem {
	/// 主连完整同花顺代码。
	pub thscode: Option<String>,
	/// 主连纯代码。
	pub ticker: Option<String>,
	/// 主连名称。
	pub name: Option<String>,
	/// 品种名称。
	pub variety_name: Option<String>,
	/// 参考来源。
	pub reference_site: Option<String>,
	/// 数据更新时间原始字符串。
	pub updated_at: Option<String>,
	/// 现货发布日期原始字符串。
	pub spot_publish_date: Option<String>,
	/// 现货指标 ID。
	pub spot_indicator_id: Option<String>,
	/// 默认口径原值。
	pub default_value: Option<String>,
	/// 现货价格。
	pub spot_price: Option<f64>,
	/// 折算现货价格。
	pub converted_spot_price: Option<f64>,
	/// 收盘价。
	pub close_price: Option<f64>,
	/// 结算价。
	pub settle_price: Option<f64>,
	/// 收盘基差。
	pub close_basis: Option<f64>,
	/// 结算基差。
	pub settle_basis: Option<f64>,
	/// 收盘基差比例。
	pub close_basis_rate: Option<f64>,
	/// 结算基差比例。
	pub settle_basis_rate: Option<f64>,
	/// 平均收盘基差。
	pub average_close_basis: Option<f64>,
	/// 平均结算基差。
	pub average_settle_basis: Option<f64>,
}

/// 期货历史基差请求参数。
///
/// 对应 GET /api/futures/basis/historical。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-basis/#basis-historical)。
#[derive(Debug, Serialize)]
pub struct FuturesBasisHistoricalRequest {
	/// 期货合约完整同花顺代码。
	pub thscode: String,
	/// 可选现货指标 ID，省略时使用上游默认口径。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub spot_indicator_id: Option<String>,
}

/// 期货历史基差响应。
///
/// 对应 GET /api/futures/basis/historical。
#[derive(Debug, Deserialize)]
pub struct FuturesBasisHistoricalResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 历史基差记录。
	#[serde(default)]
	pub item: Vec<FuturesBasisHistoricalItem>,
}

/// 期货历史基差中的单日记录。
#[derive(Debug, Deserialize)]
pub struct FuturesBasisHistoricalItem {
	/// 记录日期。
	pub date: Option<String>,
	/// 现货价格。
	pub spot_price: Option<f64>,
	/// 折算现货价格。
	pub converted_spot_price: Option<f64>,
	/// 收盘价。
	pub close_price: Option<f64>,
	/// 结算价。
	pub settle_price: Option<f64>,
	/// 收盘基差。
	pub close_basis: Option<f64>,
	/// 结算基差。
	pub settle_basis: Option<f64>,
	/// 收盘基差比例。
	pub close_basis_rate: Option<f64>,
	/// 结算基差比例。
	pub settle_basis_rate: Option<f64>,
}

/// 期货历史仓单请求参数。
///
/// 对应 GET /api/futures/warehouse-receipts/historical。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-warehouse-receipts/)。
#[derive(Debug, Serialize)]
pub struct FuturesWarehouseReceiptsHistoricalRequest {
	/// 期货合约完整同花顺代码。
	pub thscode: String,
	/// 查询开始日期，格式为 yyyy-MM-dd。
	pub start_date: String,
	/// 查询结束日期，格式为 yyyy-MM-dd，且不早于 start_date。
	pub end_date: String,
}

/// 期货历史仓单响应。
///
/// 对应 GET /api/futures/warehouse-receipts/historical。
#[derive(Debug, Deserialize)]
pub struct FuturesWarehouseReceiptsHistoricalResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 历史仓单记录。
	#[serde(default)]
	pub item: Vec<FuturesWarehouseReceiptsHistoricalItem>,
}

/// 期货历史仓单中的单条记录。
#[derive(Debug, Deserialize)]
pub struct FuturesWarehouseReceiptsHistoricalItem {
	/// 仓单日期，格式为 yyyy-MM-dd。
	pub date: Option<String>,
	/// 仓单数量。
	pub amount: Option<f64>,
	/// 仓单数量变化。
	pub amount_change: Option<f64>,
	/// 折合手数。
	pub equivalent_lots: Option<f64>,
}

/// 期货品种日持仓请求参数。
///
/// 对应 GET /api/futures/positions/variety-daily。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-variety-daily)。
#[derive(Debug, Serialize)]
pub struct FuturesPositionsVarietyDailyRequest {
	/// 交易日期，格式为 yyyy-MM-dd。
	pub date: String,
}

/// 期货品种日持仓响应。
///
/// 对应 GET /api/futures/positions/variety-daily。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsVarietyDailyResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 品种日持仓记录。
	#[serde(default)]
	pub item: Vec<FuturesPositionsVarietyDailyItem>,
}

/// 单条期货品种日持仓记录。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsVarietyDailyItem {
	/// 交易日期。
	pub date: Option<String>,
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 品种名称。
	pub variety_name: Option<String>,
	/// 成交量。
	pub volume: Option<f64>,
	/// 成交量变化。
	pub volume_change: Option<f64>,
	/// 多头持仓。
	pub long_position: Option<f64>,
	/// 多头持仓变化。
	pub long_position_change: Option<f64>,
	/// 空头持仓。
	pub short_position: Option<f64>,
	/// 空头持仓变化。
	pub short_position_change: Option<f64>,
	/// 净持仓。
	pub net_position: Option<f64>,
	/// 净持仓变化。
	pub net_position_change: Option<f64>,
	/// 20 日均价。
	pub twenty_day_avg_price: Option<f64>,
	/// 主力合约收盘价。
	pub main_close_price: Option<f64>,
	/// 指数收盘价。
	pub index_close_price: Option<f64>,
	/// 主力合约结算价。
	pub main_settle_price: Option<f64>,
	/// 风险变化值。
	pub change_risk: Option<f64>,
	/// 主力合约涨跌幅原值。
	pub main_change_ratio: Option<f64>,
	/// 最大资金原值。
	pub max_funds: Option<f64>,
	/// 资金流原值。
	pub capital_flow: Option<f64>,
}

/// 期货公司品种日持仓请求参数。
///
/// 对应 GET /api/futures/positions/company-variety-daily。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-company-variety-daily)。
#[derive(Debug, Serialize)]
pub struct FuturesPositionsCompanyVarietyDailyRequest {
	/// 交易日期，格式为 yyyy-MM-dd。
	pub date: String,
	/// 逗号分隔的 1 至 5 个大写期货品种代码。
	pub varieties: String,
}

/// 期货公司品种日持仓响应。
///
/// 对应 GET /api/futures/positions/company-variety-daily。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsCompanyVarietyDailyResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货公司品种持仓记录。
	#[serde(default)]
	pub item: Vec<FuturesPositionsCompanyVarietyDailyItem>,
}

/// 单条期货公司品种日持仓记录。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsCompanyVarietyDailyItem {
	/// 交易日期。
	pub date: Option<String>,
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 公司名称。
	pub company_name: Option<String>,
	/// 成交量。
	pub volume: Option<f64>,
	/// 成交量变化。
	pub volume_change: Option<f64>,
	/// 多头持仓。
	pub long_position: Option<f64>,
	/// 多头持仓变化。
	pub long_position_change: Option<f64>,
	/// 空头持仓。
	pub short_position: Option<f64>,
	/// 空头持仓变化。
	pub short_position_change: Option<f64>,
	/// 净持仓。
	pub net_position: Option<f64>,
	/// 净持仓变化。
	pub net_position_change: Option<f64>,
	/// 价差合约代码文本。
	pub price_spread_contract: Option<String>,
	/// 日收益。
	pub day_profit: Option<f64>,
	/// 年收益。
	pub year_profit: Option<f64>,
	/// 周胜率原值。
	pub week_win_rate: Option<f64>,
	/// 当日情绪值。
	pub day_mood: Option<f64>,
	/// 近 3 日情绪值。
	pub three_day_mood: Option<f64>,
	/// 近 5 日情绪值。
	pub five_day_mood: Option<f64>,
	/// 近 3 日净变化。
	pub three_day_net_change: Option<f64>,
	/// 近 5 日净变化。
	pub five_day_net_change: Option<f64>,
	/// 最大资金原值。
	pub max_funds: Option<f64>,
	/// 年度盈利天数。
	pub year_profit_days: Option<i64>,
}

/// 期货公司合约日持仓请求参数。
///
/// 对应 GET /api/futures/positions/contract-daily。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-contract-daily)。
#[derive(Debug, Serialize)]
pub struct FuturesPositionsContractDailyRequest {
	/// 期货合约完整同花顺代码。
	pub thscode: String,
	/// 与合约对应的大写品种代码。
	pub variety: String,
	/// 交易日期，格式为 yyyy-MM-dd。
	pub date: String,
}

/// 期货公司合约日持仓响应。
///
/// 对应 GET /api/futures/positions/contract-daily。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsContractDailyResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 查询交易日期。
	pub date: Option<String>,
	/// 公司合约持仓列表。
	#[serde(default)]
	pub position_item: Vec<FuturesPositionsContractDailyPositionItem>,
	/// 独立的公司持仓均价列表，不按数组位置与 position_item 关联。
	#[serde(default)]
	pub average_item: Vec<FuturesPositionsContractDailyAverageItem>,
}

/// 期货公司合约日持仓记录。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsContractDailyPositionItem {
	/// 交易日期。
	pub date: Option<String>,
	/// 合约完整同花顺代码。
	pub thscode: Option<String>,
	/// 合约纯代码。
	pub ticker: Option<String>,
	/// 公司名称。
	pub company_name: Option<String>,
	/// 成交量。
	pub volume: Option<f64>,
	/// 成交量变化。
	pub volume_change: Option<f64>,
	/// 多头持仓。
	pub long_position: Option<f64>,
	/// 多头持仓变化。
	pub long_position_change: Option<f64>,
	/// 空头持仓。
	pub short_position: Option<f64>,
	/// 空头持仓变化。
	pub short_position_change: Option<f64>,
	/// 净持仓。
	pub net_position: Option<f64>,
	/// 净持仓变化。
	pub net_position_change: Option<f64>,
}

/// 期货公司合约日持仓均价记录。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsContractDailyAverageItem {
	/// 均价日期。
	pub date: Option<String>,
	/// 公司多头持仓均价。
	pub company_long_avg: Option<f64>,
	/// 公司空头持仓均价。
	pub company_short_avg: Option<f64>,
}

/// 期货公司合约历史持仓请求参数。
///
/// 对应 GET /api/futures/positions/contract-historical。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-contract-historical)。
#[derive(Debug, Serialize)]
pub struct FuturesPositionsContractHistoricalRequest {
	/// 期货合约完整同花顺代码。
	pub thscode: String,
	/// 与合约对应的大写品种代码。
	pub variety: String,
	/// 期货公司名称。
	pub company: String,
	/// 查询开始日期，须在调用日前一年内，格式为 yyyy-MM-dd。
	pub start_date: String,
}

/// 期货公司合约历史持仓响应。
///
/// 对应 GET /api/futures/positions/contract-historical。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsContractHistoricalResponse {
	/// 数据生成时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 查询开始日期。
	pub start_date: String,
	/// 查询结束日期。
	pub end_date: String,
	/// 公司历史合约持仓序列。
	#[serde(default)]
	pub position_item: Vec<FuturesPositionsContractHistoricalPositionItem>,
	/// 独立的历史持仓均价序列，不按数组位置与 position_item 关联。
	#[serde(default)]
	pub average_item: Vec<FuturesPositionsContractHistoricalAverageItem>,
}

/// 期货公司合约历史持仓中的单日记录。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsContractHistoricalPositionItem {
	/// 交易日期。
	pub date: Option<String>,
	/// 合约完整同花顺代码。
	pub thscode: Option<String>,
	/// 合约纯代码。
	pub ticker: Option<String>,
	/// 公司名称。
	pub company_name: Option<String>,
	/// 成交量。
	pub volume: Option<f64>,
	/// 成交量变化。
	pub volume_change: Option<f64>,
	/// 多头持仓。
	pub long_position: Option<f64>,
	/// 多头持仓变化。
	pub long_position_change: Option<f64>,
	/// 空头持仓。
	pub short_position: Option<f64>,
	/// 空头持仓变化。
	pub short_position_change: Option<f64>,
	/// 净持仓。
	pub net_position: Option<f64>,
	/// 净持仓变化。
	pub net_position_change: Option<f64>,
}

/// 期货公司合约历史持仓均价记录。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsContractHistoricalAverageItem {
	/// 均价日期。
	pub date: Option<String>,
	/// 公司多头持仓均价。
	pub company_long_avg: Option<f64>,
	/// 公司空头持仓均价。
	pub company_short_avg: Option<f64>,
}

/// 期货公司列表响应。
///
/// 对应 GET /api/futures/positions/company-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-company-list)。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsCompanyListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期货公司列表。
	#[serde(default)]
	pub item: Vec<FuturesPositionsCompanyListItem>,
}

/// 期货公司列表中的一家公司。
#[derive(Debug, Deserialize)]
pub struct FuturesPositionsCompanyListItem {
	/// 期货公司 ID。
	pub company_id: Option<String>,
	/// 期货公司名称。
	pub company_name: Option<String>,
}

/// 期权品种列表响应。
///
/// 对应 GET /api/options/varieties/list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-varieties/)。
#[derive(Debug, Deserialize)]
pub struct OptionsVarietiesListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期权品种列表。
	#[serde(default)]
	pub item: Vec<OptionsVarietiesListItem>,
}

/// 期权品种列表中的品种及交易属性。
#[derive(Debug, Deserialize)]
pub struct OptionsVarietiesListItem {
	/// 品种代码。
	pub variety_code: Option<String>,
	/// 品种名称。
	pub name: Option<String>,
	/// 交易所代码。
	pub exchange_code: Option<String>,
	/// 交易所名称。
	pub exchange_name: Option<String>,
	/// 是否包含夜盘。
	pub has_night_session: Option<bool>,
	/// 保证金率。
	pub margin_rate: Option<f64>,
	/// 品种交易单位数量。
	pub trade_amount: Option<f64>,
	/// 价格系数。
	pub price_coefficient: Option<f64>,
	/// 价格单位。
	pub price_unit: Option<String>,
	/// 交易单位。
	pub trade_unit: Option<String>,
	/// 最小变动价位。
	pub tick_size: Option<f64>,
	/// 合约乘数。
	pub contract_multiplier: Option<f64>,
	/// 交易手续费。
	pub transaction_fee: Option<f64>,
	/// 行权手续费。
	pub exercise_fee: Option<f64>,
	/// 品种交割方式，例如 physical 或 cash。
	pub settlement_type: Option<String>,
	/// 期权品种的交易时段。
	#[serde(default)]
	pub trade_sessions: Vec<OptionsVarietiesListTradeSession>,
}

/// 期权品种资料中的交易时段。
#[derive(Debug, Deserialize)]
pub struct OptionsVarietiesListTradeSession {
	/// 时段开始时间，保留来源字符串格式。
	pub start_time: Option<String>,
	/// 时段结束时间，保留来源字符串格式。
	pub end_time: Option<String>,
	/// 时段类型。
	pub session_type: Option<String>,
}

/// 期权合约目录分页请求参数。
///
/// 对应 GET /api/options/contracts/list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-reference/#contracts-list)。
#[derive(Debug, Serialize)]
pub struct OptionsContractsListRequest {
	/// 单页条数，省略时服务端默认 100，范围为 1 至 1000。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u16>,
	/// 分页偏移量，省略时服务端默认 0。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<u64>,
}

/// 期权合约目录分页响应。
///
/// 对应 GET /api/options/contracts/list。
#[derive(Debug, Deserialize)]
pub struct OptionsContractsListResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 合约总数。
	pub total: i64,
	/// 当前页期权合约资料。
	#[serde(default)]
	pub item: Vec<OptionsContractsListItem>,
}

/// 期权合约目录中的一份合约资料。
#[derive(Debug, Deserialize)]
pub struct OptionsContractsListItem {
	/// 合约完整同花顺代码。
	pub thscode: Option<String>,
	/// 合约纯代码。
	pub ticker: Option<String>,
	/// 合约名称。
	pub name: Option<String>,
	/// 交易所代码。
	pub exchange_code: Option<String>,
	/// 期权品种代码。
	pub variety_code: Option<String>,
	/// 合约上市日期。
	pub list_date: Option<String>,
	/// 合约上市结束日期。
	pub end_date: Option<String>,
	/// 最后交易日。
	pub last_trade_date: Option<String>,
	/// 最后交割日。
	pub last_delivery_date: Option<String>,
}

/// 期权合约详情请求参数。
///
/// 对应 GET /api/options/contracts/detail。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-reference/#contracts-detail)。
#[derive(Debug, Serialize)]
pub struct OptionsContractsDetailRequest {
	/// 期权合约完整同花顺代码。
	pub thscode: String,
}

/// 期权合约详情响应。
///
/// 对应 GET /api/options/contracts/detail。
#[derive(Debug, Deserialize)]
pub struct OptionsContractsDetailResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 合约完整同花顺代码。
	pub thscode: Option<String>,
	/// 合约纯代码。
	pub ticker: Option<String>,
	/// 展示代码。
	pub display_code: Option<String>,
	/// 合约名称。
	pub name: Option<String>,
	/// 期权品种代码。
	pub variety_code: Option<String>,
	/// 拼音。
	pub pinyin: Option<String>,
	/// 合约上市日期。
	pub list_date: Option<String>,
	/// 合约上市结束日期。
	pub end_date: Option<String>,
	/// 最后交易日。
	pub last_trade_date: Option<String>,
	/// 最后交割日。
	pub last_delivery_date: Option<String>,
	/// 保证金率。
	pub margin_rate: Option<f64>,
	/// 标的代码，保留上游原值。
	pub underlying_code: Option<String>,
	/// 行权价。
	pub strike_price: Option<f64>,
	/// 行权方式，例如 bermudan、american 或 european。
	pub exercise_style: Option<String>,
	/// 期权方向，例如 call 或 put。
	pub option_type: Option<String>,
	/// 合约交易单位数量。
	pub trade_amount: Option<f64>,
}

/// 期权日线行情请求参数。
///
/// 对应 GET /api/options/prices/daily。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-prices/#prices-daily)。
#[derive(Debug, Serialize)]
pub struct OptionsPricesDailyRequest {
	/// 期权合约完整同花顺代码。
	pub thscode: String,
	/// 查询窗口起始 Unix 毫秒时间戳，须与 end 同时提供。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub start: Option<i64>,
	/// 查询窗口结束 Unix 毫秒时间戳，须与 start 同时提供且不早于 start。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub end: Option<i64>,
	/// K 线周期；端外仅支持 day_1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub time_period: Option<String>,
}

/// 期权日线行情响应。
///
/// 对应 GET /api/options/prices/daily。
#[derive(Debug, Deserialize)]
pub struct OptionsPricesDailyResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期权合约完整同花顺代码。
	pub thscode: String,
	/// 实际返回的 K 线周期。
	pub interval: String,
	/// 期权 K 线记录。
	#[serde(default)]
	pub item: Vec<OptionsPricesDailyItem>,
}

/// 期权日线行情中的一根 K 线。
#[derive(Debug, Deserialize)]
pub struct OptionsPricesDailyItem {
	/// K 线时间，Unix 毫秒时间戳。
	pub timestamp: Option<i64>,
	/// 开盘价。
	pub open_price: Option<f64>,
	/// 最高价。
	pub high_price: Option<f64>,
	/// 最低价。
	pub low_price: Option<f64>,
	/// 收盘价。
	pub close_price: Option<f64>,
	/// 成交量。
	pub volume: Option<f64>,
	/// 成交额。
	pub turnover: Option<f64>,
}

/// 期权分时行情请求参数。
///
/// 对应 GET /api/options/prices/intraday。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-prices/#prices-intraday)。
#[derive(Debug, Serialize)]
pub struct OptionsPricesIntradayRequest {
	/// 期权合约完整同花顺代码。
	pub thscode: String,
	/// 行情阶段，例如 pre_market、intraday 或 post_market。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub session: Option<String>,
	/// 交易日期；端外仅支持 0，历史日期格式为 yyyyMMdd。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub trade_date: Option<String>,
}

/// 期权分时行情响应。
///
/// 对应 GET /api/options/prices/intraday。
#[derive(Debug, Deserialize)]
pub struct OptionsPricesIntradayResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期权合约完整同花顺代码。
	pub thscode: String,
	/// 交易日期，格式为 yyyy-MM-dd。
	pub date: String,
	/// 行情阶段。
	pub session: String,
	/// 分时数据点。
	#[serde(default)]
	pub item: Vec<OptionsPricesIntradayItem>,
}

/// 期权分时行情中的一个数据点。
#[derive(Debug, Deserialize)]
pub struct OptionsPricesIntradayItem {
	/// 分时点时间，Unix 毫秒时间戳。
	pub timestamp: Option<i64>,
	/// 分时价格。
	pub price: Option<f64>,
	/// 分时成交量。
	pub volume: Option<f64>,
	/// 分时成交额。
	pub turnover: Option<f64>,
}

/// 期权交易时间轴请求参数。
///
/// 对应 GET /api/options/calendar/session-timeline。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-session-timeline/)。
#[derive(Debug, Serialize)]
pub struct OptionsCalendarSessionTimelineRequest {
	/// 期权合约完整同花顺代码。
	pub thscode: String,
}

/// 期权最近交易日时间轴响应。
///
/// 对应 GET /api/options/calendar/session-timeline。
#[derive(Debug, Deserialize)]
pub struct OptionsCalendarSessionTimelineResponse {
	/// 数据时间，Unix 毫秒时间戳。
	pub timestamp: i64,
	/// 期权合约完整同花顺代码。
	pub thscode: String,
	/// 最近交易日期，格式为 yyyy-MM-dd。
	pub trade_date: String,
	/// 时间轴时区。
	pub timezone: String,
	/// 按交易阶段组织的时间范围。
	#[serde(default)]
	pub trade_stages: Vec<OptionsCalendarSessionTimelineTradeStage>,
	/// 按交易所阶段组织的时间范围。
	#[serde(default)]
	pub exchange_sessions: Vec<OptionsCalendarSessionTimelineExchangeSession>,
}

/// 期权时间轴中的交易阶段。
#[derive(Debug, Deserialize)]
pub struct OptionsCalendarSessionTimelineTradeStage {
	/// 交易阶段标识。
	pub trade_period: Option<String>,
	/// 该交易阶段覆盖的时间范围。
	#[serde(default)]
	pub trade_ranges: Vec<OptionsCalendarSessionTimelineRange>,
}

/// 期权时间轴中的交易所阶段。
#[derive(Debug, Deserialize)]
pub struct OptionsCalendarSessionTimelineExchangeSession {
	/// 交易所阶段标识。
	pub trade_phase: Option<String>,
	/// 该交易所阶段覆盖的时间范围。
	#[serde(default)]
	pub phase_range: Vec<OptionsCalendarSessionTimelineRange>,
}

/// 期权时间轴中的一个时间范围。
#[derive(Debug, Deserialize)]
pub struct OptionsCalendarSessionTimelineRange {
	/// 范围开始时间，Unix 毫秒时间戳。
	pub begin_time: Option<i64>,
	/// 范围结束时间，Unix 毫秒时间戳。
	pub end_time: Option<i64>,
}

/// 日期范围异动解读请求参数。
///
/// 对应 GET /api/news/anomaly/analysis。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-anomaly-analysis/)。
#[derive(Debug, Serialize)]
pub struct NewsAnomalyAnalysisRequest {
	/// 查询开始日期，格式为 yyyy-MM-dd。
	pub begin_date: String,
	/// 查询结束日期，格式为 yyyy-MM-dd。
	pub end_date: String,
	/// 可选的同花顺标的编码；省略时查询全量结果。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub thscode: Option<String>,
}

/// 日期范围异动解读响应。
///
/// 对应 GET /api/news/anomaly/analysis。
#[derive(Debug, Deserialize)]
pub struct NewsAnomalyAnalysisResponse {
	/// 异动解读列表。
	#[serde(default)]
	pub items: Vec<NewsAnomalyAnalysisItem>,
	/// 标记数据是否被截断。
	pub was_truncated: bool,
}

/// 单条日期范围异动解读。
#[derive(Debug, Deserialize)]
pub struct NewsAnomalyAnalysisItem {
	/// 异动解读 ID。
	pub analysis_id: String,
	/// 内容所属域。
	pub domain: Option<String>,
	/// 异动解读内容。
	pub analysis_content: Option<String>,
	/// 关键词列表。
	pub key_word_list: Option<Vec<String>>,
	/// 异动类型。
	pub anomaly_type: Option<String>,
	/// 标签编码。
	pub tag_code: Option<String>,
	/// 标签名称。
	pub tag_name: Option<String>,
	/// 相关内容结果页地址。
	pub link_url: String,
	/// 异动解读发生时间，保留来源整数。
	pub create_time: Option<i64>,
	/// 最后一次异动时间，保留来源整数。
	pub last_anomaly_time: Option<i64>,
	/// 首次解读时间，保留来源整数。
	pub first_publish_time: Option<i64>,
	/// 标签编码变更时间，保留来源整数。
	pub tag_code_update_time: Option<i64>,
}

/// 资讯详情请求参数。
///
/// 对应 GET /api/news/article/detail。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-article-detail/)。
#[derive(Debug, Serialize)]
pub struct NewsArticleDetailRequest {
	/// 客户端类型，例如 WEB、WEB_ENCRYPTED、PC 或 PC_LIST。
	pub client_type: String,
	/// 密文资讯标识。
	pub encoded_seq: String,
}

/// 资讯详情响应。
///
/// 对应 GET /api/news/article/detail。
#[derive(Debug, Deserialize)]
pub struct NewsArticleDetailResponse {
	/// 请求中的密文资讯序列号。
	pub encoded_seq: String,
	/// 资讯标题。
	pub title: String,
	/// 作者。
	pub author: Option<String>,
	/// 资讯摘要。
	pub summary: Option<String>,
	/// HTML 格式的资讯正文。
	pub content: String,
	/// 来源名称。
	pub source: Option<String>,
	/// 发布时间，Unix 毫秒时间戳。
	pub publish_time_ms: i64,
	/// 是否为快讯。
	pub is_kuaixun: Option<bool>,
}

/// 快讯列表请求参数。
///
/// 对应 GET /api/news/flash/list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-flash/#快讯列表)。
#[derive(Debug, Serialize)]
pub struct NewsFlashListRequest {
	/// 快讯栏目 ID。
	pub tag_id: i64,
	/// 不透明分页序号，首屏传字符串 0。
	pub seq: String,
}

/// 快讯列表响应。
///
/// 对应 GET /api/news/flash/list。
#[derive(Debug, Deserialize)]
pub struct NewsFlashListResponse {
	/// 快讯记录列表。
	#[serde(default)]
	pub items: Vec<NewsFlashListItem>,
}

/// 快讯列表中的单条记录。
#[derive(Debug, Deserialize)]
pub struct NewsFlashListItem {
	/// 不透明内容 ID，以十进制字符串保留。
	pub id: String,
	/// 不透明分页序号，以十进制字符串保留。
	pub seq: String,
	/// 快讯标题。
	pub title: String,
	/// 密文文章详情跳转地址。
	pub encoded_url: String,
	/// 快讯摘要。
	pub summary: Option<String>,
	/// 快讯栏目标签。
	#[serde(default)]
	pub tags: Vec<NewsFlashListTag>,
	/// 快讯类型。
	#[serde(rename = "type")]
	pub flash_type: i64,
	/// 创建时间，Unix 毫秒时间戳。
	pub create_time_ms: i64,
	/// 更新时间，Unix 毫秒时间戳。
	pub update_time_ms: i64,
	/// 封面地址。
	pub pic_url: Option<String>,
}

/// 快讯列表记录中的栏目标签。
#[derive(Debug, Deserialize)]
pub struct NewsFlashListTag {
	/// 栏目标签 ID。
	pub id: i64,
	/// 栏目名称。
	pub name: String,
}

/// 快讯刷新请求参数。
///
/// 对应 GET /api/news/flash/refresh。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-flash/#快讯刷新)。
#[derive(Debug, Serialize)]
pub struct NewsFlashRefreshRequest {
	/// 快讯栏目 ID。
	pub tag_id: i64,
	/// 调用方已知的不透明分页序号。
	pub seq: String,
	/// 已知快讯创建时间，Unix 毫秒值且须能整除 1000。
	pub create_time_ms: i64,
}

/// 快讯刷新响应。
///
/// 对应 GET /api/news/flash/refresh。
#[derive(Debug, Deserialize)]
pub struct NewsFlashRefreshResponse {
	/// 刷新得到的快讯记录列表。
	#[serde(default)]
	pub items: Vec<NewsFlashRefreshItem>,
}

/// 快讯刷新结果中的单条记录。
#[derive(Debug, Deserialize)]
pub struct NewsFlashRefreshItem {
	/// 不透明内容 ID，以十进制字符串保留。
	pub id: String,
	/// 不透明分页序号，以十进制字符串保留。
	pub seq: String,
	/// 快讯标题。
	pub title: String,
	/// 密文文章详情跳转地址。
	pub encoded_url: String,
	/// 快讯摘要。
	pub summary: Option<String>,
	/// 快讯栏目标签。
	#[serde(default)]
	pub tags: Vec<NewsFlashRefreshTag>,
	/// 快讯类型。
	#[serde(rename = "type")]
	pub flash_type: i64,
	/// 创建时间，Unix 毫秒时间戳。
	pub create_time_ms: i64,
	/// 更新时间，Unix 毫秒时间戳。
	pub update_time_ms: i64,
	/// 封面地址。
	pub pic_url: Option<String>,
}

/// 快讯刷新结果中的栏目标签。
#[derive(Debug, Deserialize)]
pub struct NewsFlashRefreshTag {
	/// 栏目标签 ID。
	pub id: i64,
	/// 栏目名称。
	pub name: String,
}

/// 公告详情请求参数。
///
/// 对应 GET /api/news/notice/detail。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-notice-detail/)。
#[derive(Debug, Serialize)]
pub struct NewsNoticeDetailRequest {
	/// 不透明公告序号。
	pub seq: String,
}

/// 公告详情与解读响应。
///
/// 对应 GET /api/news/notice/detail。
#[derive(Debug, Deserialize)]
pub struct NewsNoticeDetailResponse {
	/// 公告序号。
	pub seq: String,
	/// 公告 GUID。
	pub guid: Option<String>,
	/// 公告标题。
	pub title: String,
	/// 财报类公告的报告期。
	pub report_period: Option<String>,
	/// 公告结构化解读。
	pub summary: Option<NewsNoticeDetailSummary>,
	/// 月度公告结构化解读。
	pub monthly_report_interpretation: Option<NewsNoticeDetailMonthlyInterpretation>,
}

/// 公告结构化解读。
#[derive(Debug, Deserialize)]
pub struct NewsNoticeDetailSummary {
	/// 公告类型。
	pub notice_type: String,
	/// 公告解读项。
	#[serde(default)]
	pub items: Vec<NewsNoticeDetailSummaryItem>,
}

/// 公告结构化解读中的一项。
#[derive(Debug, Deserialize)]
pub struct NewsNoticeDetailSummaryItem {
	/// 解读项标题。
	pub title: String,
	/// 解读项内容。
	pub content: String,
}

/// 月度公告解读。
#[derive(Debug, Deserialize)]
pub struct NewsNoticeDetailMonthlyInterpretation {
	/// 公告类型。
	pub notice_type: String,
	/// 是否包含解读发现。
	pub has_findings: bool,
	/// 月度解读发现列表。
	#[serde(default)]
	pub findings: Vec<NewsNoticeDetailFinding>,
	/// 月度解读摘要 HTML。
	pub summary_html: String,
}

/// 月度公告解读中的一项发现。
#[derive(Debug, Deserialize)]
pub struct NewsNoticeDetailFinding {
	/// 发现标题。
	pub title: String,
	/// 发现内容块。
	#[serde(default)]
	pub blocks: Vec<NewsNoticeDetailBlock>,
}

/// 月度公告解读发现中的内容块。
#[derive(Debug, Deserialize)]
pub struct NewsNoticeDetailBlock {
	/// 内容块小标题。
	pub sub_title: String,
	/// 内容块 HTML 正文。
	pub content_html: String,
}

/// 个股分时新闻请求参数。
///
/// 对应 GET /api/news/stock/timeline-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-stock-timeline/)。
#[derive(Debug, Serialize)]
pub struct NewsStockTimelineListRequest {
	/// 完整同花顺标的代码。
	pub thscode: String,
	/// 分页偏移量，首屏传 first，后续原样回传接口返回值。
	pub offset: String,
	/// 每页条数，范围为 1 至 100。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub size: Option<u16>,
}

/// 个股分时新闻响应。
///
/// 对应 GET /api/news/stock/timeline-list。
#[derive(Debug, Deserialize)]
pub struct NewsStockTimelineListResponse {
	/// 个股新闻记录。
	#[serde(default)]
	pub items: Vec<NewsStockTimelineListItem>,
	/// 是否还有下一页。
	pub has_more: bool,
	/// 下一页分页偏移量。
	pub offset: String,
}

/// 个股分时新闻中的单条记录。
#[derive(Debug, Deserialize)]
pub struct NewsStockTimelineListItem {
	/// 内容 ID。
	pub id: String,
	/// 内容类型。
	#[serde(rename = "type")]
	pub content_type: Option<i64>,
	/// 新闻标题。
	pub title: String,
	/// 作者。
	pub author: Option<String>,
	/// 新闻来源。
	pub source: Option<String>,
	/// 新闻摘要。
	pub summary: Option<String>,
	/// 发布时间，Unix 毫秒时间戳。
	pub publish_time_ms: Option<i64>,
	/// 新闻跳转地址。
	pub jump_url: String,
	/// 新闻图片地址。
	pub pic_url: Option<String>,
}

/// 热门深度专题列表请求参数。
///
/// 对应 GET /api/news/topic/hot-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-topics/)。
#[derive(Debug, Serialize)]
pub struct NewsTopicHotListRequest {
	/// 热门专题栏目 ID。
	pub tab_id: i64,
	/// 分页游标，后续请求原样回传。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub cursor: Option<String>,
	/// 每页条数，服务端默认 10，范围为 1 至 10。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub limit: Option<u8>,
	/// 是否只查询重要内容。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub important_only: Option<bool>,
}

/// 热门深度专题列表响应。
///
/// 对应 GET /api/news/topic/hot-list。
#[derive(Debug, Deserialize)]
pub struct NewsTopicHotListResponse {
	/// 热门专题内容列表。
	#[serde(default)]
	pub items: Vec<NewsTopicHotListItem>,
	/// 下一页游标。
	pub next_cursor: Option<String>,
	/// 是否还有下一页。
	pub has_more: bool,
}

/// 热门深度专题中的单条内容。
#[derive(Debug, Deserialize)]
pub struct NewsTopicHotListItem {
	/// 不透明内容 ID，以十进制字符串保留。
	pub id: String,
	/// 专题标题。
	pub title: String,
	/// 封面地址。
	pub cover: Option<String>,
	/// 专题最终跳转地址。
	pub url: String,
	/// 专题内容类型。
	#[serde(rename = "type")]
	pub content_type: Option<String>,
	/// SEO 标识。
	pub seo_key: Option<String>,
	/// 传播链路字段。
	pub propagation_chain: Option<String>,
	/// 重要内容标识。
	pub important_flag: Option<i64>,
	/// 置顶标识。
	pub pinned_flag: Option<i64>,
	/// 置顶标签。
	pub pin_label: Option<String>,
	/// 来源创建时间。
	pub source_created_at: Option<String>,
	/// 来源更新时间。
	pub source_updated_at: Option<String>,
}

/// 港股新股递表记录分页请求参数。
///
/// 对应 GET /api/hk-share/ipo/application-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/hk-share-ipo/)。
#[derive(Debug, Serialize)]
pub struct HkShareIpoApplicationListRequest {
	/// 页码，从 1 开始，省略时默认为 1。
	#[serde(skip_serializing_if = "Option::is_none")]
	pub page: Option<u32>,
}

/// 港股新股递表记录响应。
///
/// 对应 GET /api/hk-share/ipo/application-list。
#[derive(Debug, Deserialize)]
pub struct HkShareIpoApplicationListResponse {
	/// 递表记录。
	#[serde(default)]
	pub item: Vec<HkShareIpoApplicationListItem>,
	/// 分页信息。
	pub pagination: HkShareIpoApplicationListPagination,
}

/// 港股新股递表记录中的单条申请。
#[derive(Debug, Deserialize)]
pub struct HkShareIpoApplicationListItem {
	/// 递表公司名称。
	pub company_name: String,
	/// 递表日期。
	pub application_date: Option<String>,
}

/// 港股新股递表记录分页信息。
#[derive(Debug, Deserialize)]
pub struct HkShareIpoApplicationListPagination {
	/// 当前页码，从 1 开始。
	pub page: u32,
	/// 每页记录条数。
	pub size: u32,
	/// 记录总数，来源未提供时为空。
	pub total: Option<i64>,
	/// 是否存在下一页。
	pub has_next: bool,
}

/// 港股认购与待上市日历请求参数。
///
/// 对应 GET /api/hk-share/ipo/calendar-list。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/hk-share-ipo/)。
#[derive(Debug, Serialize)]
pub struct HkShareIpoCalendarListRequest {
	/// 发行阶段，可传 subscribable 或 awaiting_listing。
	pub status: String,
}

/// 港股认购与待上市日历响应。
///
/// 对应 GET /api/hk-share/ipo/calendar-list。
#[derive(Debug, Deserialize)]
pub struct HkShareIpoCalendarListResponse {
	/// 查询发行阶段。
	pub status: String,
	/// 发行记录列表。
	#[serde(default)]
	pub item: Vec<HkShareIpoCalendarListItem>,
}

/// 港股认购与待上市日历中的发行记录。
#[derive(Debug, Deserialize)]
pub struct HkShareIpoCalendarListItem {
	/// 发行记录标识。
	pub issue_code: String,
	/// 正式证券完整同花顺代码，尚未确认时为空。
	pub thscode: Option<String>,
	/// 发行股票名称。
	pub name: String,
	/// 上市日期。
	pub listing_date: Option<String>,
	/// 已确定的发行价，单位为港元。
	pub issue_price: Option<f64>,
	/// 币种代码。
	pub currency: Option<String>,
	/// 公共招股截止日期。
	pub subscription_end_date: Option<String>,
	/// 业务返回的入场费，单位为港元。
	pub entry_fee: Option<f64>,
	/// 招股价展示文本。
	pub issue_price_text: Option<String>,
}

/// 港股新股发行详情请求参数。
///
/// 对应 GET /api/hk-share/ipo/issue-detail。见[官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/hk-share-ipo/)。
#[derive(Debug, Serialize)]
pub struct HkShareIpoIssueDetailRequest {
	/// 日历返回的发行记录标识，最多 32 个字符。
	pub issue_code: String,
}

/// 港股新股发行详情响应。
///
/// 对应 GET /api/hk-share/ipo/issue-detail。
#[derive(Debug, Deserialize)]
pub struct HkShareIpoIssueDetailResponse {
	/// 发行记录标识。
	pub issue_code: String,
	/// 金额币种。
	pub currency: String,
	/// 招股价格区间。
	pub issue_price_range: Option<HkShareIpoIssueDetailPriceRange>,
	/// 每手股数。
	pub lot_size: Option<u64>,
	/// 业务返回的入场费，单位为港元。
	pub entry_fee: Option<f64>,
}

/// 港股新股发行价格区间。
#[derive(Debug, Deserialize)]
pub struct HkShareIpoIssueDetailPriceRange {
	/// 招股价下限，单位为港元。
	pub lower: Option<f64>,
	/// 招股价上限，单位为港元。
	pub upper: Option<f64>,
}
