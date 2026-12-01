pub mod types;
use serde::{Serialize, de::DeserializeOwned};

const DEFAULT_URL: &str = "https://fuyao.aicubes.cn";

/// 同花顺金融数据 API 客户端。
///
/// 客户端复用底层 HTTP 连接，并在每个请求中自动携带 `X-api-key` 请求头。
/// 通过 [`HiThinkFinancialClient::new`] 创建实例后，可调用各数据接口方法。
pub struct HiThinkFinancialClient {
	/// API 服务的基础地址。
	///
	/// 默认值为 `https://fuyao.aicubes.cn`，请求方法会在此地址后拼接具体接口路径。
	base_url: String,
	/// 用于 API 身份认证的密钥。
	///
	/// 该值仅用于构造请求头，不会在日志、错误消息或接口返回值中暴露。
	api_key: String,
	/// 可复用连接池、超时配置和传输状态的底层 HTTP 客户端。
	///
	/// 由 [`reqwest::Client`] 管理，应随 `HiThinkFinancialClient` 一同长期复用，避免为每次请求重复创建连接池。
	inner: reqwest::Client,
}

impl HiThinkFinancialClient {
	/// 使用 API Key 创建客户端。
	pub fn new(ak: &str) -> Self {
		HiThinkFinancialClient {
			base_url: DEFAULT_URL.to_string(),
			api_key: ak.to_string(),
			inner: reqwest::Client::new(),
		}
	}

	/// 发送带查询参数的 GET 请求，校验统一响应信封并返回业务数据。
	///
	/// HTTP 请求失败、HTTP 状态码非成功或 API 业务状态码非零时返回错误。
	pub async fn request<T, Q>(&self, path: &str, req: Option<Q>) -> anyhow::Result<T>
	where
		T: DeserializeOwned,
		Q: Serialize,
	{
		let mut url = reqwest::Url::parse(&self.base_url)?.join(path)?;
		let mut qs = String::new();
		if let Some(req) = req {
			qs = serde_urlencoded::to_string(req)?;
		}

		if !qs.is_empty() {
			url.set_query(Some(&qs));
		}

		let response = self
			.inner
			.get(url)
			.header("X-api-key", &self.api_key)
			.send()
			.await?
			.error_for_status()?;

		let res = response.json::<types::ApiResponse<T>>().await?;
		if res.code != 0 {
			anyhow::bail!(
				"API request failed: path={path}, code={}, message={}, request_id={}",
				res.code,
				res.message,
				res.request_id,
			)
		}

		res.data.ok_or_else(|| anyhow::anyhow!("API response missing data: path={path}"))
	}

	/// 按 thscode、ticker 或中英文名称检索标的，支持跨市场消歧和子串匹配。
	///
	/// 接口地址：`GET /api/meta/tickers/search`。
	///
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/ticker-search/)。
	///
	/// `limit` 省略时由服务端使用默认值 10。
	pub async fn ticker_search(
		&self,
		req: types::TickerSearchRequest,
	) -> anyhow::Result<types::TickerSearchResponse> {
		const PATH: &str = "api/meta/tickers/search";

		self.request(PATH, Some(req)).await
	}

	/// 检索标的，可同时按交易所和多个资产类别筛选。
	pub async fn ticker_search_with_filters(
		&self,
		req: types::TickerSearchQuery,
	) -> anyhow::Result<types::TickerSearchResponse> {
		const PATH: &str = "api/meta/tickers/search";

		self.request(PATH, Some(req)).await
	}

	/// 分页获取标的代码表。省略资产类别时，服务端返回全部类型。
	///
	/// 接口地址：`GET /api/meta/tickers/list`。
	pub async fn ticker_list(
		&self,
		req: types::TickerListRequest,
	) -> anyhow::Result<types::TickerListResponse> {
		const PATH: &str = "api/meta/tickers/list";

		self.request(PATH, Some(req)).await
	}

	/// 分页获取标的代码表，可同时筛选多个资产类别。
	pub async fn ticker_list_with_filters(
		&self,
		req: types::TickerListQuery,
	) -> anyhow::Result<types::TickerListResponse> {
		const PATH: &str = "api/meta/tickers/list";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只基金的基本资料。
	///
	/// 接口地址：`GET /api/fund/profile/detail`。
	pub async fn fund_profile_detail(
		&self,
		req: types::FundProfileDetailRequest,
	) -> anyhow::Result<types::FundProfileDetailResponse> {
		const PATH: &str = "api/fund/profile/detail";

		self.request(PATH, Some(req)).await
	}

	/// 获取基金定期披露的重仓股票及其持仓占比。
	///
	/// 接口地址：`GET /api/fund/portfolio/holdings`。
	pub async fn fund_portfolio_holdings(
		&self,
		req: types::FundPortfolioHoldingsRequest,
	) -> anyhow::Result<types::FundPortfolioHoldingsResponse> {
		const PATH: &str = "api/fund/portfolio/holdings";

		self.request(PATH, Some(req)).await
	}

	/// 获取基金单位净值和复权净值序列。
	///
	/// 接口地址：`GET /api/fund/performance/nav`。
	pub async fn fund_performance_nav(
		&self,
		req: types::FundPerformanceNavRequest,
	) -> anyhow::Result<types::FundPerformanceNavResponse> {
		const PATH: &str = "api/fund/performance/nav";

		self.request(PATH, Some(req)).await
	}

	/// 获取基金近一月、近一年和成立以来等区间收益率。
	///
	/// 接口地址：`GET /api/fund/performance/returns`。
	pub async fn fund_performance_returns(
		&self,
		req: types::FundPerformanceReturnsRequest,
	) -> anyhow::Result<types::FundPerformanceReturnsResponse> {
		const PATH: &str = "api/fund/performance/returns";

		self.request(PATH, Some(req)).await
	}

	/// 获取基金机构、个人投资者与持有人结构。
	///
	/// 接口地址：`GET /api/fund/holders/detail`。
	pub async fn fund_holders_detail(
		&self,
		req: types::FundHoldersDetailRequest,
	) -> anyhow::Result<types::FundHoldersDetailResponse> {
		const PATH: &str = "api/fund/holders/detail";

		self.request(PATH, Some(req)).await
	}

	/// 获取最多 100 只场内 ETF 或 LOF 的最新行情快照。
	///
	/// 接口地址：`GET /api/fund/market/snapshot`。
	pub async fn fund_market_snapshot(
		&self,
		req: types::FundMarketSnapshotRequest,
	) -> anyhow::Result<types::FundMarketSnapshotResponse> {
		const PATH: &str = "api/fund/market/snapshot";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只 ETF 的前复权历史日 K 线，查询窗口最长五个自然年。
	///
	/// 接口地址：`GET /api/fund/market/historical`。
	pub async fn fund_market_historical(
		&self,
		req: types::FundMarketHistoricalRequest,
	) -> anyhow::Result<types::FundMarketHistoricalResponse> {
		const PATH: &str = "api/fund/market/historical";

		self.request(PATH, Some(req)).await
	}

	/// 批量获取最多 10 只 ETF 的前复权历史日 K 线。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/market/historical-batch`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-market/#historical-batch)
	pub async fn fund_market_historical_batch(
		&self,
		req: types::FundMarketHistoricalBatchRequest,
	) -> anyhow::Result<types::FundMarketHistoricalBatchResponse> {
		const PATH: &str = "api/fund/market/historical-batch";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只或多只 A 股的最新行情快照，或按分页遍历全市场快照。
	///
	/// 接口地址：`GET /api/a-share/prices/snapshot`。
	pub async fn a_share_prices_snapshot(
		&self,
		req: types::ASharePricesSnapshotRequest,
	) -> anyhow::Result<types::PricesSnapshotResponse> {
		const PATH: &str = "api/a-share/prices/snapshot";

		self.request(PATH, Some(req)).await
	}

	/// 批量获取 A 股最新估值快照。
	///
	/// 接口地址：`GET /api/a-share/valuations/snapshot`。
	pub async fn a_share_valuations_snapshot(
		&self,
		req: types::AShareValuationsSnapshotRequest,
	) -> anyhow::Result<types::AShareValuationsSnapshotResponse> {
		const PATH: &str = "api/a-share/valuations/snapshot";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只 A 股在指定时间区间内的历史日 K 线。
	/// 接口地址：`GET /api/a-share/prices/historical`。
	pub async fn a_share_prices_historical(
		&self,
		req: types::ASharePricesHistoricalRequest,
	) -> anyhow::Result<types::ASharePricesHistoricalResponse> {
		const PATH: &str = "api/a-share/prices/historical";

		self.request(PATH, Some(req)).await
	}

	/// 批量获取最多 10 只 A 股的历史日线、周线或月线。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/prices/historical-batch`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/prices/#historical-batch)
	pub async fn a_share_prices_historical_batch(
		&self,
		req: types::ASharePricesHistoricalBatchRequest,
	) -> anyhow::Result<types::ASharePricesHistoricalBatchResponse> {
		const PATH: &str = "api/a-share/prices/historical-batch";

		self.request(PATH, Some(req)).await
	}

	/// 获取全市场近十年未复权日 K Parquet 文件的短时有效下载链接。
	///
	/// 接口地址：`GET /api/dump/market-dumps/daily-k/download-url`。
	pub async fn market_dump_daily_k_download_url(
		&self,
	) -> anyhow::Result<types::MarketDumpDownloadUrlResponse> {
		const PATH: &str = "api/dump/market-dumps/daily-k/download-url";

		self.request::<types::MarketDumpDownloadUrlResponse, ()>(PATH, None).await
	}

	/// 获取全市场最近十个交易日未复权日 K Parquet 文件的短时有效下载链接。
	///
	/// 接口地址：`GET /api/dump/market-dumps/daily-k-10d/download-url`。
	pub async fn market_dump_daily_k_10d_download_url(
		&self,
	) -> anyhow::Result<types::MarketDumpDownloadUrlResponse> {
		const PATH: &str = "api/dump/market-dumps/daily-k-10d/download-url";

		self.request::<types::MarketDumpDownloadUrlResponse, ()>(PATH, None).await
	}

	/// 获取全市场复权因子 Parquet 文件的短时有效下载链接。
	///
	/// 接口地址：`GET /api/dump/market-dumps/adjustment-factors/download-url`。
	pub async fn market_dump_adjustment_factors_download_url(
		&self,
	) -> anyhow::Result<types::MarketDumpDownloadUrlResponse> {
		const PATH: &str = "api/dump/market-dumps/adjustment-factors/download-url";

		self.request::<types::MarketDumpDownloadUrlResponse, ()>(PATH, None).await
	}

	/// 获取单只 A 股的现金分红和送股复权因子事件流。
	///
	/// 接口地址：`GET /api/a-share/corporate-actions/adjustment-factors`。
	pub async fn adjustment_factors(
		&self,
		req: types::AdjustmentFactorsRequest,
	) -> anyhow::Result<types::AdjustmentFactorsResponse> {
		const PATH: &str = "api/a-share/corporate-actions/adjustment-factors";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只 A 股的整体合并利润表多期序列。
	///
	/// 接口地址：`GET /api/a-share/financials/income-statements`。
	pub async fn income_statements(
		&self,
		req: types::FinancialStatementsRequest,
	) -> anyhow::Result<types::FinancialStatementsResponse<types::IncomeStatementItem>> {
		const PATH: &str = "api/a-share/financials/income-statements";

		self.request(PATH, Some(req)).await
	}

	/// 批量获取最多 10 只 A 股的整体合并利润表。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/financials/income-statements-batch`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/financials/#income-statements-batch)
	pub async fn income_statements_batch(
		&self,
		req: types::IncomeStatementsBatchRequest,
	) -> anyhow::Result<types::IncomeStatementsBatchResponse> {
		const PATH: &str = "api/a-share/financials/income-statements-batch";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只 A 股的整体合并资产负债表多期序列。
	///
	/// 接口地址：`GET /api/a-share/financials/balance-sheets`。
	pub async fn balance_sheets(
		&self,
		req: types::FinancialStatementsRequest,
	) -> anyhow::Result<types::FinancialStatementsResponse<types::BalanceSheetItem>> {
		const PATH: &str = "api/a-share/financials/balance-sheets";

		self.request(PATH, Some(req)).await
	}

	/// 批量获取最多 10 只 A 股的整体合并资产负债表。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/financials/balance-sheets-batch`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/financials/#balance-sheets-batch)
	pub async fn balance_sheets_batch(
		&self,
		req: types::BalanceSheetsBatchRequest,
	) -> anyhow::Result<types::BalanceSheetsBatchResponse> {
		const PATH: &str = "api/a-share/financials/balance-sheets-batch";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只 A 股的整体合并现金流量表多期序列。
	///
	/// 接口地址：`GET /api/a-share/financials/cash-flow-statements`。
	pub async fn cash_flow_statements(
		&self,
		req: types::FinancialStatementsRequest,
	) -> anyhow::Result<types::FinancialStatementsResponse<types::CashFlowStatementItem>> {
		const PATH: &str = "api/a-share/financials/cash-flow-statements";

		self.request(PATH, Some(req)).await
	}

	/// 批量获取最多 10 只 A 股的整体合并现金流量表。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/financials/cash-flow-statements-batch`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/financials/#cash-flow-statements-batch)
	pub async fn cash_flow_statements_batch(
		&self,
		req: types::CashFlowStatementsBatchRequest,
	) -> anyhow::Result<types::CashFlowStatementsBatchResponse> {
		const PATH: &str = "api/a-share/financials/cash-flow-statements-batch";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只 A 股指定报告期的成长、盈利、偿债、营运和现金流指标。
	///
	/// 接口地址：`GET /api/a-share/financials/indicators`。
	pub async fn financial_indicators(
		&self,
		req: types::FinancialIndicatorsRequest,
	) -> anyhow::Result<types::FinancialIndicatorsResponse> {
		const PATH: &str = "api/a-share/financials/indicators";

		self.request(PATH, Some(req)).await
	}

	/// 获取从今日向前一年的 A 股交易日序列。
	///
	/// 接口地址：`GET /api/a-share/calendar/trading-days`。
	pub async fn trading_days(&self) -> anyhow::Result<types::TradingDaysResponse> {
		const PATH: &str = "api/a-share/calendar/trading-days";

		self.request::<types::TradingDaysResponse, ()>(PATH, None).await
	}

	/// 查询指定闭区间内的 A 股交易日，起止日期使用 `yyyyMMdd`，单次最多十个自然年。
	pub async fn trading_days_in_range(
		&self,
		req: types::TradingDaysRangeRequest,
	) -> anyhow::Result<types::TradingDaysResponse> {
		const PATH: &str = "api/a-share/calendar/trading-days";

		self.request(PATH, Some(req)).await
	}

	/// 按标签获取同花顺指数列表。
	///
	/// 接口地址：`GET /api/a-share-index/catalog/ths-index-list`。
	pub async fn ths_index_list(
		&self,
		req: types::ThsIndexListRequest,
	) -> anyhow::Result<types::ThsIndexListResponse> {
		const PATH: &str = "api/a-share-index/catalog/ths-index-list";

		self.request(PATH, Some(req)).await
	}

	/// 获取指定同花顺指数或标准指数的当前成分股列表。
	///
	/// 接口地址：`GET /api/a-share-index/constituents/ths-stock-list`。
	pub async fn ths_index_constituents(
		&self,
		req: types::ThsIndexConstituentsRequest,
	) -> anyhow::Result<types::ThsIndexConstituentsResponse> {
		const PATH: &str = "api/a-share-index/constituents/ths-stock-list";

		self.request(PATH, Some(req)).await
	}

	/// 按代码列表获取指数、板块或行业指数的最新行情快照。
	///
	/// 接口地址：`GET /api/a-share-index/prices/snapshot`。
	pub async fn index_prices_snapshot(
		&self,
		req: types::IndexPricesSnapshotRequest,
	) -> anyhow::Result<types::PricesSnapshotResponse> {
		const PATH: &str = "api/a-share-index/prices/snapshot";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只指数、板块或行业指数的历史日 K 线。
	///
	/// 接口地址：`GET /api/a-share-index/prices/historical`。
	pub async fn index_prices_historical(
		&self,
		req: types::IndexPricesHistoricalRequest,
	) -> anyhow::Result<types::IndexPricesHistoricalResponse> {
		const PATH: &str = "api/a-share-index/prices/historical";

		self.request(PATH, Some(req)).await
	}

	/// 批量获取最多 10 只交易所指数或同花顺板块指数的历史日 K 线。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share-index/prices/historical-batch`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/a-share-index/#historical-batch)
	pub async fn index_prices_historical_batch(
		&self,
		req: types::IndexPricesHistoricalBatchRequest,
	) -> anyhow::Result<types::IndexPricesHistoricalBatchResponse> {
		const PATH: &str = "api/a-share-index/prices/historical-batch";

		self.request(PATH, Some(req)).await
	}

	/// 按交易日、分页和排序条件获取 A 股涨停及连板股票池。
	///
	/// 接口地址：`GET /api/a-share/special-data/limit-up-pool`。
	pub async fn limit_up_pool(
		&self,
		req: types::LimitUpPoolRequest,
	) -> anyhow::Result<types::LimitUpPoolResponse> {
		const PATH: &str = "api/a-share/special-data/limit-up-pool";

		self.request(PATH, Some(req)).await
	}

	/// 获取近三十个交易日的 A 股连板梯队矩阵。
	///
	/// 接口地址：`GET /api/a-share/special-data/limit-up-ladder`。
	pub async fn limit_up_ladder(&self) -> anyhow::Result<types::LimitUpLadderResponse> {
		const PATH: &str = "api/a-share/special-data/limit-up-ladder";

		self.request::<types::LimitUpLadderResponse, ()>(PATH, None).await
	}

	/// 获取 A 股热度排名飙升榜。
	///
	/// 接口地址：`GET /api/a-share/special-data/skyrocket-list`。
	pub async fn skyrocket_list(
		&self,
		req: types::HotRankingRequest,
	) -> anyhow::Result<types::HotRankingResponse> {
		const PATH: &str = "api/a-share/special-data/skyrocket-list";

		self.request(PATH, Some(req)).await
	}

	/// 获取 A 股热股榜单。
	///
	/// 接口地址：`GET /api/a-share/special-data/hot-stock-list`。
	pub async fn hot_stock_list(
		&self,
		req: types::HotRankingRequest,
	) -> anyhow::Result<types::HotRankingResponse> {
		const PATH: &str = "api/a-share/special-data/hot-stock-list";

		self.request(PATH, Some(req)).await
	}

	/// 获取指定自然日的 A 股历史热股排行。
	///
	/// 接口地址：`GET /api/a-share/special-data/hot-stock-list-history`。
	pub async fn hot_stock_list_history(
		&self,
		req: types::HotStockListHistoryRequest,
	) -> anyhow::Result<types::HotStockListHistoryResponse> {
		const PATH: &str = "api/a-share/special-data/hot-stock-list-history";

		self.request(PATH, Some(req)).await
	}

	/// 获取单只 A 股在指定日期区间内的热榜排名走势。
	///
	/// 接口地址：`GET /api/a-share/special-data/hot-stock-rank-trend`。
	pub async fn hot_stock_rank_trend(
		&self,
		req: types::HotStockRankTrendRequest,
	) -> anyhow::Result<types::HotStockRankTrendResponse> {
		const PATH: &str = "api/a-share/special-data/hot-stock-rank-trend";

		self.request(PATH, Some(req)).await
	}

	/// 获取当日个股异动原因列表，可按异动标签过滤。
	///
	/// 接口地址：`GET /api/a-share/special-data/anomaly-analysis-list`。
	pub async fn anomaly_analysis_list(
		&self,
		req: types::AnomalyAnalysisListRequest,
	) -> anyhow::Result<types::AnomalyAnalysisResponse> {
		const PATH: &str = "api/a-share/special-data/anomaly-analysis-list";

		self.request(PATH, Some(req)).await
	}

	/// 按同花顺代码批量获取当日个股异动原因。
	///
	/// 接口地址：`GET /api/a-share/special-data/anomaly-analysis-stock`。
	pub async fn anomaly_analysis_stock(
		&self,
		req: types::AnomalyAnalysisStockRequest,
	) -> anyhow::Result<types::AnomalyAnalysisResponse> {
		const PATH: &str = "api/a-share/special-data/anomaly-analysis-stock";

		self.request(PATH, Some(req)).await
	}

	/// 获取全部、机构或游资维度的 A 股龙虎榜榜单。
	///
	/// 接口地址：`GET /api/a-share/special-data/dragon-tiger-list`。
	pub async fn dragon_tiger_list(
		&self,
		req: types::DragonTigerListRequest,
	) -> anyhow::Result<types::DragonTigerListResponse> {
		const PATH: &str = "api/a-share/special-data/dragon-tiger-list";

		self.request(PATH, Some(req)).await
	}
	/// 按完整股票代码反查所属行业、概念、地域和特色指数。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share-index/constituents/ths-index-list-by-stock`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/a-share-index/#stock-sector-memberships)
	pub async fn ths_index_list_by_stock(
		&self,
		req: types::ThsIndexListByStockRequest,
	) -> anyhow::Result<types::ThsIndexListByStockResponse> {
		const PATH: &str = "api/a-share-index/constituents/ths-index-list-by-stock";

		self.request(PATH, Some(req)).await
	}

	/// 按交易日获取跌停股票池，支持分页和排序。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/limit-down-pool`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/limit-up-data/#跌停股票池)
	pub async fn limit_down_pool(
		&self,
		req: types::LimitDownPoolRequest,
	) -> anyhow::Result<types::LimitDownPoolResponse> {
		const PATH: &str = "api/a-share/special-data/limit-down-pool";

		self.request(PATH, Some(req)).await
	}

	/// 按交易日获取涨停后开板的股票，支持分页和排序。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/limit-break-pool`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/limit-up-data/#炸板股票池)
	pub async fn limit_break_pool(
		&self,
		req: types::LimitBreakPoolRequest,
	) -> anyhow::Result<types::LimitBreakPoolResponse> {
		const PATH: &str = "api/a-share/special-data/limit-break-pool";

		self.request(PATH, Some(req)).await
	}

	/// 获取封板率、涨停家数和各档位的连板晋级统计。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/limit-up-statistics`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/limit-up-statistics/)
	pub async fn limit_up_statistics(
		&self,
		req: types::LimitUpStatisticsRequest,
	) -> anyhow::Result<types::LimitUpStatisticsResponse> {
		const PATH: &str = "api/a-share/special-data/limit-up-statistics";

		self.request(PATH, Some(req)).await
	}

	/// 批量获取 A 股集合竞价的实时或终态快照。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/auction/snapshot`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/auction/#a股集合竞价快照)
	pub async fn a_share_auction_snapshot(
		&self,
		req: types::AShareAuctionSnapshotRequest,
	) -> anyhow::Result<types::AShareAuctionSnapshotResponse> {
		const PATH: &str = "api/a-share/auction/snapshot";

		self.request(PATH, Some(req)).await
	}

	/// 按日期获取短线风向标股票的集合竞价涨跌幅与标签。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/auction/short-term-benchmark`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/auction/#短线风向标竞价基准)
	pub async fn a_share_auction_short_term_benchmark(
		&self,
		req: types::AShareAuctionShortTermBenchmarkRequest,
	) -> anyhow::Result<types::AShareAuctionShortTermBenchmarkResponse> {
		const PATH: &str = "api/a-share/auction/short-term-benchmark";

		self.request(PATH, Some(req)).await
	}

	/// 按交易日、市场和异动类型筛选集合竞价个股机会。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/auction-stock-opportunities`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/auction-opportunities/#集合竞价个股机会筛选)
	pub async fn auction_stock_opportunities(
		&self,
		req: types::AuctionStockOpportunitiesRequest,
	) -> anyhow::Result<types::AuctionStockOpportunitiesResponse> {
		const PATH: &str = "api/a-share/special-data/auction-stock-opportunities";

		self.request(PATH, Some(req)).await
	}

	/// 获取集合竞价个股机会的可查询日期与默认历史日期。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/auction-opportunity-dates`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/auction-opportunities/#集合竞价可选交易日期)
	pub async fn auction_opportunity_dates(
		&self,
	) -> anyhow::Result<types::AuctionOpportunityDatesResponse> {
		const PATH: &str = "api/a-share/special-data/auction-opportunity-dates";

		self.request(PATH, Some(types::AuctionOpportunityDatesRequest {})).await
	}

	/// 按市场和发行阶段查询 A 股新股发行及申购日历。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/ipo/calendar-list`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/a-share-ipo/)
	pub async fn a_share_ipo_calendar_list(
		&self,
		req: types::AShareIpoCalendarListRequest,
	) -> anyhow::Result<types::AShareIpoCalendarListResponse> {
		const PATH: &str = "api/a-share/ipo/calendar-list";

		self.request(PATH, Some(req)).await
	}

	/// 查询指定龙虎榜营业部的代表战绩。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/dragon-tiger-department-classic-record`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-department/#营业部经典战绩)
	pub async fn dragon_tiger_department_classic_record(
		&self,
		req: types::DragonTigerDepartmentClassicRecordRequest,
	) -> anyhow::Result<types::DragonTigerDepartmentClassicRecordResponse> {
		const PATH: &str = "api/a-share/special-data/dragon-tiger-department-classic-record";

		self.request(PATH, Some(req)).await
	}

	/// 按营业部查询历史龙虎榜记录，支持分页、排序和净买入金额筛选。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/dragon-tiger-department-history`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-department/#营业部历史上榜记录)
	pub async fn dragon_tiger_department_history(
		&self,
		req: types::DragonTigerDepartmentHistoryRequest,
	) -> anyhow::Result<types::DragonTigerDepartmentHistoryResponse> {
		const PATH: &str = "api/a-share/special-data/dragon-tiger-department-history";

		self.request(PATH, Some(req)).await
	}

	/// 查询个股在一日或三日上榜区间内的机构成交和席位明细。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/dragon-tiger-stock-institution`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/dragon-tiger-institution/)
	pub async fn dragon_tiger_stock_institution(
		&self,
		req: types::DragonTigerStockInstitutionRequest,
	) -> anyhow::Result<types::DragonTigerStockInstitutionResponse> {
		const PATH: &str = "api/a-share/special-data/dragon-tiger-stock-institution";

		self.request(PATH, Some(req)).await
	}

	/// 分页查询当前或历史的严重异动和重点监控记录。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/a-share/special-data/abnormal-monitor-list`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/abnormal-monitor/)
	pub async fn abnormal_monitor_list(
		&self,
		req: types::AbnormalMonitorListRequest,
	) -> anyhow::Result<types::AbnormalMonitorListResponse> {
		const PATH: &str = "api/a-share/special-data/abnormal-monitor-list";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金经理履历、收益和雷达图对比数据。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/managers/detail`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#基金经理详情)
	pub async fn fund_managers_detail(
		&self,
		req: types::FundManagersDetailRequest,
	) -> anyhow::Result<types::FundManagersDetailResponse> {
		const PATH: &str = "api/fund/managers/detail";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金经理的获奖记录、重仓资产和投资经历。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/managers/experience`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#从业经历)
	pub async fn fund_managers_experience(
		&self,
		req: types::FundManagersExperienceRequest,
	) -> anyhow::Result<types::FundManagersExperienceResponse> {
		const PATH: &str = "api/fund/managers/experience";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金经理的代表基金、投资理念和行业偏好。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/managers/investment-style`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#投资风格)
	pub async fn fund_managers_investment_style(
		&self,
		req: types::FundManagersInvestmentStyleRequest,
	) -> anyhow::Result<types::FundManagersInvestmentStyleResponse> {
		const PATH: &str = "api/fund/managers/investment-style";

		self.request(PATH, Some(req)).await
	}

	/// 按指定区间查询基金经理收益与同类及基准收益序列。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/managers/performance`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-managers/#基金经理业绩)
	pub async fn fund_managers_performance(
		&self,
		req: types::FundManagersPerformanceRequest,
	) -> anyhow::Result<types::FundManagersPerformanceResponse> {
		const PATH: &str = "api/fund/managers/performance";

		self.request(PATH, Some(req)).await
	}

	/// 按报告期查询基金披露的历史股票持仓。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/portfolio/stock-history`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金历史股票持仓)
	pub async fn fund_portfolio_stock_history(
		&self,
		req: types::FundPortfolioStockHistoryRequest,
	) -> anyhow::Result<types::FundPortfolioStockHistoryResponse> {
		const PATH: &str = "api/fund/portfolio/stock-history";

		self.request(PATH, Some(req)).await
	}

	/// 按报告期查询基金披露的历史债券持仓。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/portfolio/bond-history`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金历史债券持仓)
	pub async fn fund_portfolio_bond_history(
		&self,
		req: types::FundPortfolioBondHistoryRequest,
	) -> anyhow::Result<types::FundPortfolioBondHistoryResponse> {
		const PATH: &str = "api/fund/portfolio/bond-history";

		self.request(PATH, Some(req)).await
	}

	/// 列出基金股票持仓的可查询报告期。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/portfolio/stock-report-dates`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金股票持仓报告日期)
	pub async fn fund_portfolio_stock_report_dates(
		&self,
		req: types::FundPortfolioStockReportDatesRequest,
	) -> anyhow::Result<types::FundPortfolioStockReportDatesResponse> {
		const PATH: &str = "api/fund/portfolio/stock-report-dates";

		self.request(PATH, Some(req)).await
	}

	/// 列出基金债券持仓的可查询报告期。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/portfolio/bond-report-dates`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金债券持仓报告日期)
	pub async fn fund_portfolio_bond_report_dates(
		&self,
		req: types::FundPortfolioBondReportDatesRequest,
	) -> anyhow::Result<types::FundPortfolioBondReportDatesResponse> {
		const PATH: &str = "api/fund/portfolio/bond-report-dates";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金各报告期的大类资产配置比例。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/portfolio/asset-allocation`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金资产配置)
	pub async fn fund_portfolio_asset_allocation(
		&self,
		req: types::FundPortfolioAssetAllocationRequest,
	) -> anyhow::Result<types::FundPortfolioAssetAllocationResponse> {
		const PATH: &str = "api/fund/portfolio/asset-allocation";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金各报告期的行业配置比例。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/portfolio/industry-allocation`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-portfolio/#基金行业配置)
	pub async fn fund_portfolio_industry_allocation(
		&self,
		req: types::FundPortfolioIndustryAllocationRequest,
	) -> anyhow::Result<types::FundPortfolioIndustryAllocationResponse> {
		const PATH: &str = "api/fund/portfolio/industry-allocation";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金定期报告中的利润、净值和增长率等指标。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/financials/indicators`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金财务指标)
	pub async fn fund_financials_indicators(
		&self,
		req: types::FundFinancialsIndicatorsRequest,
	) -> anyhow::Result<types::FundFinancialsIndicatorsResponse> {
		const PATH: &str = "api/fund/financials/indicators";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金各报告期的收入、费用和利润。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/financials/income-statements`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金利润表)
	pub async fn fund_financials_income_statements(
		&self,
		req: types::FundFinancialsIncomeStatementsRequest,
	) -> anyhow::Result<types::FundFinancialsIncomeStatementsResponse> {
		const PATH: &str = "api/fund/financials/income-statements";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金各报告期的资产、负债和所有者权益。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/financials/balance-sheets`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-financials/#基金资产负债表)
	pub async fn fund_financials_balance_sheets(
		&self,
		req: types::FundFinancialsBalanceSheetsRequest,
	) -> anyhow::Result<types::FundFinancialsBalanceSheetsResponse> {
		const PATH: &str = "api/fund/financials/balance-sheets";

		self.request(PATH, Some(req)).await
	}

	/// 批量查询最多 20 只基金的最新单位净值与复权净值。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/performance/nav-snapshot`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金最新净值快照)
	pub async fn fund_performance_nav_snapshot(
		&self,
		req: types::FundPerformanceNavSnapshotRequest,
	) -> anyhow::Result<types::FundPerformanceNavSnapshotResponse> {
		const PATH: &str = "api/fund/performance/nav-snapshot";

		self.request(PATH, Some(req)).await
	}

	/// 在指定时间范围内查询基金日频的波动、趋势和估值指标。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/performance/indicators-historical`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金历史业绩指标)
	pub async fn fund_performance_indicators_historical(
		&self,
		req: types::FundPerformanceIndicatorsHistoricalRequest,
	) -> anyhow::Result<types::FundPerformanceIndicatorsHistoricalResponse> {
		const PATH: &str = "api/fund/performance/indicators-historical";

		self.request(PATH, Some(req)).await
	}

	/// 查询单只或多只基金在各统计区间的最大回撤。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/performance/drawdowns`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-performance/#基金最大回撤)
	pub async fn fund_performance_drawdowns(
		&self,
		req: types::FundPerformanceDrawdownsRequest,
	) -> anyhow::Result<types::FundPerformanceDrawdownsResponse> {
		const PATH: &str = "api/fund/performance/drawdowns";

		self.request(PATH, Some(req)).await
	}

	/// 按分类汇总 QDII 基金的额度、数量与可购状态。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/quota/summary`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-quota/#qdii额度汇总)
	pub async fn fund_quota_summary(
		&self,
		req: types::FundQuotaSummaryRequest,
	) -> anyhow::Result<types::FundQuotaSummaryResponse> {
		const PATH: &str = "api/fund/quota/summary";

		self.request(PATH, Some(req)).await
	}

	/// 按分类查询 QDII 基金的申购额度，支持可购状态筛选。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/quota/list`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-quota/#qdii额度列表)
	pub async fn fund_quota_list(
		&self,
		req: types::FundQuotaListRequest,
	) -> anyhow::Result<types::FundQuotaListResponse> {
		const PATH: &str = "api/fund/quota/list";

		self.request(PATH, Some(req)).await
	}

	/// 根据给定买卖条件和买入规则查询回测结果。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/backtest/result`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-backtest/#基金在线回测)
	pub async fn fund_backtest_result(
		&self,
		req: types::FundBacktestResultRequest,
	) -> anyhow::Result<types::FundBacktestResultResponse> {
		const PATH: &str = "api/fund/backtest/result";

		self.request(PATH, Some(req)).await
	}

	/// 列出回测买卖条件可用的指标和操作符。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/backtest/indicators`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-backtest/#基金回测可用指标)
	pub async fn fund_backtest_indicators(
		&self,
	) -> anyhow::Result<types::FundBacktestIndicatorsResponse> {
		const PATH: &str = "api/fund/backtest/indicators";

		self.request(PATH, Some(types::FundBacktestIndicatorsRequest {})).await
	}

	/// 按基金公司 ID 查询公司资料与管理规模。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/companies/detail`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-company/)
	pub async fn fund_companies_detail(
		&self,
		req: types::FundCompaniesDetailRequest,
	) -> anyhow::Result<types::FundCompaniesDetailResponse> {
		const PATH: &str = "api/fund/companies/detail";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金历次分红及分红汇总。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/corporate-actions/dividends`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-corporate-actions/)
	pub async fn fund_corporate_actions_dividends(
		&self,
		req: types::FundCorporateActionsDividendsRequest,
	) -> anyhow::Result<types::FundCorporateActionsDividendsResponse> {
		const PATH: &str = "api/fund/corporate-actions/dividends";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金及其同类分组的诊断数据。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/diagnostics/detail`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-diagnostics/)
	pub async fn fund_diagnostics_detail(
		&self,
		req: types::FundDiagnosticsDetailRequest,
	) -> anyhow::Result<types::FundDiagnosticsDetailResponse> {
		const PATH: &str = "api/fund/diagnostics/detail";

		self.request(PATH, Some(req)).await
	}

	/// 查询基金定期披露的前十大持有人。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/holders/top`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-holders/#基金前十大持有人)
	pub async fn fund_holders_top(
		&self,
		req: types::FundHoldersTopRequest,
	) -> anyhow::Result<types::FundHoldersTopResponse> {
		const PATH: &str = "api/fund/holders/top";

		self.request(PATH, Some(req)).await
	}

	/// 按基金查询资讯列表，支持游标翻页。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/news/article-list`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-news/)
	pub async fn fund_news_article_list(
		&self,
		req: types::FundNewsArticleListRequest,
	) -> anyhow::Result<types::FundNewsArticleListResponse> {
		const PATH: &str = "api/fund/news/article-list";

		self.request(PATH, Some(req)).await
	}

	/// 查询当前募集或即将募集的基金。
	///
	/// 接口地址为 `GET https://fuyao.aicubes.cn/api/fund/offerings/list`。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/fund-offerings/)
	pub async fn fund_offerings_list(
		&self,
		req: types::FundOfferingsListRequest,
	) -> anyhow::Result<types::FundOfferingsListResponse> {
		const PATH: &str = "api/fund/offerings/list";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货品种目录及交易属性。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/varieties/list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-varieties/)
	pub async fn futures_varieties_list(
		&self,
	) -> anyhow::Result<types::FuturesVarietiesListResponse> {
		const PATH: &str = "api/futures/varieties/list";

		self.request(PATH, None::<()>).await
	}

	/// 查询期货品种所属板块。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/variety-plates/list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-variety-plates/)
	pub async fn futures_variety_plates_list(
		&self,
	) -> anyhow::Result<types::FuturesVarietyPlatesListResponse> {
		const PATH: &str = "api/futures/variety-plates/list";

		self.request(PATH, None::<()>).await
	}

	/// 查询期货主连资料。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/contracts/main-continuous-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-contracts-extended/#futures-main-continuous)
	pub async fn futures_contracts_main_continuous_list(
		&self,
	) -> anyhow::Result<types::FuturesContractsMainContinuousListResponse> {
		const PATH: &str = "api/futures/contracts/main-continuous-list";

		self.request(PATH, None::<()>).await
	}

	/// 查询期货主力合约。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/contracts/main-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-contracts-extended/#futures-main-contracts)
	pub async fn futures_contracts_main_list(
		&self,
	) -> anyhow::Result<types::FuturesContractsMainListResponse> {
		const PATH: &str = "api/futures/contracts/main-list";

		self.request(PATH, None::<()>).await
	}

	/// 查询期货次主力合约。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/contracts/secondary-main-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-contracts-extended/#futures-secondary-main-contracts)
	pub async fn futures_contracts_secondary_main_list(
		&self,
	) -> anyhow::Result<types::FuturesContractsSecondaryMainListResponse> {
		const PATH: &str = "api/futures/contracts/secondary-main-list";

		self.request(PATH, None::<()>).await
	}

	/// 查询期货商品指数合约列表。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/contracts/commodity-index-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-contracts-extended/#futures-commodity-indexes)
	pub async fn futures_contracts_commodity_index_list(
		&self,
	) -> anyhow::Result<types::FuturesContractsCommodityIndexListResponse> {
		const PATH: &str = "api/futures/contracts/commodity-index-list";

		self.request(PATH, None::<()>).await
	}

	/// 按完整同花顺代码查询期货合约详情。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/contracts/detail>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-reference/#contracts-detail)
	pub async fn futures_contracts_detail(
		&self,
		req: types::FuturesContractsDetailRequest,
	) -> anyhow::Result<types::FuturesContractsDetailResponse> {
		const PATH: &str = "api/futures/contracts/detail";

		self.request(PATH, Some(req)).await
	}

	/// 分页查询期货合约基础资料。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/contracts/list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-reference/#contracts-list)
	pub async fn futures_contracts_list(
		&self,
		req: types::FuturesContractsListRequest,
	) -> anyhow::Result<types::FuturesContractsListResponse> {
		const PATH: &str = "api/futures/contracts/list";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货合约或商品指数的 K 线行情。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/prices/daily>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-prices/#prices-daily)
	pub async fn futures_prices_daily(
		&self,
		req: types::FuturesPricesDailyRequest,
	) -> anyhow::Result<types::FuturesPricesDailyResponse> {
		const PATH: &str = "api/futures/prices/daily";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货合约或商品指数的分时行情。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/prices/intraday>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-prices/#prices-intraday)
	pub async fn futures_prices_intraday(
		&self,
		req: types::FuturesPricesIntradayRequest,
	) -> anyhow::Result<types::FuturesPricesIntradayResponse> {
		const PATH: &str = "api/futures/prices/intraday";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货合约在日期区间内的交易日和交易时段安排。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/calendar/trading-schedule>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-calendar/)
	pub async fn futures_calendar_trading_schedule(
		&self,
		req: types::FuturesCalendarTradingScheduleRequest,
	) -> anyhow::Result<types::FuturesCalendarTradingScheduleResponse> {
		const PATH: &str = "api/futures/calendar/trading-schedule";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货合约最近交易日的交易时间轴。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/calendar/session-timeline>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-session-timeline/)
	pub async fn futures_calendar_session_timeline(
		&self,
		req: types::FuturesCalendarSessionTimelineRequest,
	) -> anyhow::Result<types::FuturesCalendarSessionTimelineResponse> {
		const PATH: &str = "api/futures/calendar/session-timeline";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货主连最新基差。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/basis/main-continuous-latest>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-basis/#basis-main-continuous-latest)
	pub async fn futures_basis_main_continuous_latest(
		&self,
	) -> anyhow::Result<types::FuturesBasisMainContinuousLatestResponse> {
		const PATH: &str = "api/futures/basis/main-continuous-latest";

		self.request(PATH, None::<()>).await
	}

	/// 查询期货合约的历史基差。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/basis/historical>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-basis/#basis-historical)
	pub async fn futures_basis_historical(
		&self,
		req: types::FuturesBasisHistoricalRequest,
	) -> anyhow::Result<types::FuturesBasisHistoricalResponse> {
		const PATH: &str = "api/futures/basis/historical";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货合约的历史仓单数据。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/warehouse-receipts/historical>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-warehouse-receipts/)
	pub async fn futures_warehouse_receipts_historical(
		&self,
		req: types::FuturesWarehouseReceiptsHistoricalRequest,
	) -> anyhow::Result<types::FuturesWarehouseReceiptsHistoricalResponse> {
		const PATH: &str = "api/futures/warehouse-receipts/historical";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货品种指定交易日的汇总持仓。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/positions/variety-daily>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-variety-daily)
	pub async fn futures_positions_variety_daily(
		&self,
		req: types::FuturesPositionsVarietyDailyRequest,
	) -> anyhow::Result<types::FuturesPositionsVarietyDailyResponse> {
		const PATH: &str = "api/futures/positions/variety-daily";

		self.request(PATH, Some(req)).await
	}

	/// 查询多个期货品种的公司日持仓。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/positions/company-variety-daily>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-company-variety-daily)
	pub async fn futures_positions_company_variety_daily(
		&self,
		req: types::FuturesPositionsCompanyVarietyDailyRequest,
	) -> anyhow::Result<types::FuturesPositionsCompanyVarietyDailyResponse> {
		const PATH: &str = "api/futures/positions/company-variety-daily";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货合约指定交易日的公司持仓与均价序列。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/positions/contract-daily>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-contract-daily)
	pub async fn futures_positions_contract_daily(
		&self,
		req: types::FuturesPositionsContractDailyRequest,
	) -> anyhow::Result<types::FuturesPositionsContractDailyResponse> {
		const PATH: &str = "api/futures/positions/contract-daily";

		self.request(PATH, Some(req)).await
	}

	/// 查询指定期货公司在日期区间内的合约历史持仓。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/positions/contract-historical>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-contract-historical)
	pub async fn futures_positions_contract_historical(
		&self,
		req: types::FuturesPositionsContractHistoricalRequest,
	) -> anyhow::Result<types::FuturesPositionsContractHistoricalResponse> {
		const PATH: &str = "api/futures/positions/contract-historical";

		self.request(PATH, Some(req)).await
	}

	/// 查询期货公司列表。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/futures/positions/company-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/futures-positions/#positions-company-list)
	pub async fn futures_positions_company_list(
		&self,
	) -> anyhow::Result<types::FuturesPositionsCompanyListResponse> {
		const PATH: &str = "api/futures/positions/company-list";

		self.request(PATH, None::<()>).await
	}

	/// 查询期权品种目录及交易属性。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/options/varieties/list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-varieties/)
	pub async fn options_varieties_list(
		&self,
	) -> anyhow::Result<types::OptionsVarietiesListResponse> {
		const PATH: &str = "api/options/varieties/list";

		self.request(PATH, None::<()>).await
	}

	/// 分页查询期权合约基础资料。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/options/contracts/list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-reference/#contracts-list)
	pub async fn options_contracts_list(
		&self,
		req: types::OptionsContractsListRequest,
	) -> anyhow::Result<types::OptionsContractsListResponse> {
		const PATH: &str = "api/options/contracts/list";

		self.request(PATH, Some(req)).await
	}

	/// 按完整同花顺代码查询期权合约详情。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/options/contracts/detail>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-reference/#contracts-detail)
	pub async fn options_contracts_detail(
		&self,
		req: types::OptionsContractsDetailRequest,
	) -> anyhow::Result<types::OptionsContractsDetailResponse> {
		const PATH: &str = "api/options/contracts/detail";

		self.request(PATH, Some(req)).await
	}

	/// 查询期权合约的 K 线行情。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/options/prices/daily>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-prices/#prices-daily)
	pub async fn options_prices_daily(
		&self,
		req: types::OptionsPricesDailyRequest,
	) -> anyhow::Result<types::OptionsPricesDailyResponse> {
		const PATH: &str = "api/options/prices/daily";

		self.request(PATH, Some(req)).await
	}

	/// 查询期权合约的分时行情。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/options/prices/intraday>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-prices/#prices-intraday)
	pub async fn options_prices_intraday(
		&self,
		req: types::OptionsPricesIntradayRequest,
	) -> anyhow::Result<types::OptionsPricesIntradayResponse> {
		const PATH: &str = "api/options/prices/intraday";

		self.request(PATH, Some(req)).await
	}

	/// 查询期权合约最近交易日的交易时间轴。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/options/calendar/session-timeline>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/options-session-timeline/)
	pub async fn options_calendar_session_timeline(
		&self,
		req: types::OptionsCalendarSessionTimelineRequest,
	) -> anyhow::Result<types::OptionsCalendarSessionTimelineResponse> {
		const PATH: &str = "api/options/calendar/session-timeline";

		self.request(PATH, Some(req)).await
	}

	/// 查询日期范围内的资讯异动解读。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/news/anomaly/analysis>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-anomaly-analysis/)
	pub async fn news_anomaly_analysis(
		&self,
		req: types::NewsAnomalyAnalysisRequest,
	) -> anyhow::Result<types::NewsAnomalyAnalysisResponse> {
		const PATH: &str = "api/news/anomaly/analysis";

		self.request(PATH, Some(req)).await
	}

	/// 查询密文资讯详情。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/news/article/detail>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-article-detail/)
	pub async fn news_article_detail(
		&self,
		req: types::NewsArticleDetailRequest,
	) -> anyhow::Result<types::NewsArticleDetailResponse> {
		const PATH: &str = "api/news/article/detail";

		self.request(PATH, Some(req)).await
	}

	/// 按栏目及分页序号查询快讯列表。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/news/flash/list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-flash/#快讯列表)
	pub async fn news_flash_list(
		&self,
		req: types::NewsFlashListRequest,
	) -> anyhow::Result<types::NewsFlashListResponse> {
		const PATH: &str = "api/news/flash/list";

		self.request(PATH, Some(req)).await
	}

	/// 按调用方已知序号和创建时间刷新快讯。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/news/flash/refresh>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-flash/#快讯刷新)
	pub async fn news_flash_refresh(
		&self,
		req: types::NewsFlashRefreshRequest,
	) -> anyhow::Result<types::NewsFlashRefreshResponse> {
		const PATH: &str = "api/news/flash/refresh";

		self.request(PATH, Some(req)).await
	}

	/// 按不透明公告序号查询公告详情与结构化解读。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/news/notice/detail>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-notice-detail/)
	pub async fn news_notice_detail(
		&self,
		req: types::NewsNoticeDetailRequest,
	) -> anyhow::Result<types::NewsNoticeDetailResponse> {
		const PATH: &str = "api/news/notice/detail";

		self.request(PATH, Some(req)).await
	}

	/// 查询指定标的的个股分时新闻并支持游标翻页。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/news/stock/timeline-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-stock-timeline/)
	pub async fn news_stock_timeline_list(
		&self,
		req: types::NewsStockTimelineListRequest,
	) -> anyhow::Result<types::NewsStockTimelineListResponse> {
		const PATH: &str = "api/news/stock/timeline-list";

		self.request(PATH, Some(req)).await
	}

	/// 按栏目查询热门深度专题并支持游标分页。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/news/topic/hot-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/news-topics/)
	pub async fn news_topic_hot_list(
		&self,
		req: types::NewsTopicHotListRequest,
	) -> anyhow::Result<types::NewsTopicHotListResponse> {
		const PATH: &str = "api/news/topic/hot-list";

		self.request(PATH, Some(req)).await
	}

	/// 分页查询港股公司递表记录。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/hk-share/ipo/application-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/hk-share-ipo/)
	pub async fn hk_share_ipo_application_list(
		&self,
		req: types::HkShareIpoApplicationListRequest,
	) -> anyhow::Result<types::HkShareIpoApplicationListResponse> {
		const PATH: &str = "api/hk-share/ipo/application-list";

		self.request(PATH, Some(req)).await
	}

	/// 查询港股可认购或待上市新股日历。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/hk-share/ipo/calendar-list>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/hk-share-ipo/)
	pub async fn hk_share_ipo_calendar_list(
		&self,
		req: types::HkShareIpoCalendarListRequest,
	) -> anyhow::Result<types::HkShareIpoCalendarListResponse> {
		const PATH: &str = "api/hk-share/ipo/calendar-list";

		self.request(PATH, Some(req)).await
	}

	/// 按发行记录标识查询港股新股发行详情。
	///
	/// 接口地址为 GET <https://fuyao.aicubes.cn/api/hk-share/ipo/issue-detail>。
	/// [官方接口文档](https://fuyao.aicubes.cn/docs/api-reference/hk-share-ipo/)
	pub async fn hk_share_ipo_issue_detail(
		&self,
		req: types::HkShareIpoIssueDetailRequest,
	) -> anyhow::Result<types::HkShareIpoIssueDetailResponse> {
		const PATH: &str = "api/hk-share/ipo/issue-detail";

		self.request(PATH, Some(req)).await
	}
}

#[cfg(test)]
mod tests {
	use super::{HiThinkFinancialClient, types};
	use std::{
		io::{Read, Write},
		net::TcpListener,
		thread,
		time::Duration,
	};

	fn spawn_server(response_body: String) -> (String, thread::JoinHandle<String>) {
		let listener = TcpListener::bind("127.0.0.1:0").unwrap();
		let address = listener.local_addr().unwrap();
		let server = thread::spawn(move || {
			let (mut stream, _) = listener.accept().unwrap();
			stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
			let mut request = Vec::new();
			let mut buffer = [0_u8; 1_024];

			loop {
				let read = stream.read(&mut buffer).unwrap();
				if read == 0 {
					break;
				}
				request.extend_from_slice(&buffer[..read]);
				if request.windows(4).any(|window| window == b"\r\n\r\n") {
					break;
				}
			}

			let response_head = format!(
				"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
				response_body.len()
			);
			stream.write_all(response_head.as_bytes()).unwrap();
			stream.write_all(response_body.as_bytes()).unwrap();

			String::from_utf8(request).unwrap()
		});

		(format!("http://{address}/"), server)
	}

	fn client_for(base_url: String) -> HiThinkFinancialClient {
		HiThinkFinancialClient {
			base_url,
			api_key: "test-api-key".to_string(),
			inner: reqwest::Client::builder().no_proxy().build().unwrap(),
		}
	}

	fn batch_response(
		mut data: serde_json::Value,
		thscode: &str,
		empty_thscode: &str,
		record: serde_json::Value,
	) -> String {
		data["item"] = serde_json::json!([
			{ "thscode": thscode, "timestamp": 1767110400000_i64, "item": [record] },
			{ "thscode": empty_thscode, "timestamp": null, "item": [] }
		]);
		serde_json::json!({
			"code": 0, "message": "success", "request_id": "batch-request", "data": data
		})
		.to_string()
	}

	#[tokio::test]
	async fn historical_batches_use_their_own_paths_queries_and_groups() {
		let bar = serde_json::json!({
			"date_ms": 1767110400000_i64,
			"open_price": 4.725, "high_price": 4.769, "low_price": 4.687,
			"close_price": 4.759, "volume": 332046160, "turnover": 1709347700
		});
		let start = 1_735_660_800_000_i64;
		let end = 1_767_196_800_000_i64;

		let (base_url, server) = spawn_server(batch_response(
			serde_json::json!({ "interval": "1mo", "adjust": "backward" }),
			"600519.SH",
			"000001.SZ",
			bar.clone(),
		));
		let stock = client_for(base_url)
			.a_share_prices_historical_batch(types::ASharePricesHistoricalBatchRequest {
				thscodes: "600519.SH,000001.SZ,600519.SH".into(),
				interval: types::ASharePricesHistoricalBatchInterval::Month1,
				start,
				end,
				adjust: Some(types::PriceAdjust::Backward),
			})
			.await
			.unwrap();
		let request = server.join().unwrap();
		assert!(request.starts_with(
			"GET /api/a-share/prices/historical-batch?thscodes=600519.SH%2C000001.SZ%2C600519.SH&interval=1mo&start=1735660800000&end=1767196800000&adjust=backward HTTP/1.1\r\n"
		));
		assert!(request.to_ascii_lowercase().contains("x-api-key: test-api-key\r\n"));
		assert_eq!(stock.interval, types::ASharePricesHistoricalBatchInterval::Month1);
		assert_eq!(stock.adjust, types::PriceAdjust::Backward);
		assert_eq!(stock.item[0].thscode, "600519.SH");
		assert_eq!(stock.item[0].timestamp, Some(1_767_110_400_000));
		assert_eq!(stock.item[0].item[0].close_price, 4.759);
		assert_eq!(stock.item[1].thscode, "000001.SZ");
		assert_eq!(stock.item[1].timestamp, None);
		assert!(stock.item[1].item.is_empty());

		let (base_url, server) = spawn_server(batch_response(
			serde_json::json!({ "interval": "1d", "adjust": null }),
			"000001.SH",
			"399001.SZ",
			bar.clone(),
		));
		let index = client_for(base_url)
			.index_prices_historical_batch(types::IndexPricesHistoricalBatchRequest {
				thscodes: "000001.SH,399001.SZ".into(),
				interval: types::PriceInterval::Day1,
				start,
				end,
			})
			.await
			.unwrap();
		assert!(server.join().unwrap().starts_with(
			"GET /api/a-share-index/prices/historical-batch?thscodes=000001.SH%2C399001.SZ&interval=1d&start=1735660800000&end=1767196800000 HTTP/1.1\r\n"
		));
		assert_eq!(index.adjust, None);
		assert_eq!(index.item[0].item[0].date_ms, 1_767_110_400_000);
		assert_eq!(index.item[1].timestamp, None);
		assert!(index.item[1].item.is_empty());

		let (base_url, server) = spawn_server(batch_response(
			serde_json::json!({ "interval": "1d", "adjust": null }),
			"510300.SH",
			"159915.SZ",
			bar,
		));
		let etf = client_for(base_url)
			.fund_market_historical_batch(types::FundMarketHistoricalBatchRequest {
				thscodes: "510300.SH,159915.SZ".into(),
				interval: None,
				start,
				end,
			})
			.await
			.unwrap();
		assert!(server.join().unwrap().starts_with(
			"GET /api/fund/market/historical-batch?thscodes=510300.SH%2C159915.SZ&start=1735660800000&end=1767196800000 HTTP/1.1\r\n"
		));
		assert_eq!(etf.interval, types::PriceInterval::Day1);
		assert_eq!(etf.adjust, None);
		assert_eq!(etf.item[0].item[0].close_price, 4.759);
		assert_eq!(etf.item[1].timestamp, None);
		assert!(etf.item[1].item.is_empty());
	}

	#[tokio::test]
	async fn financial_batches_use_their_own_paths_queries_and_report_rows() {
		let metadata = serde_json::json!({
			"thscode": "600519.SH", "ticker": "600519", "period": "annual",
			"fiscal_year": 2024, "fiscal_period": "FY", "report_date_ms": 1767110400000_i64,
			"period_end_ms": 1767110400000_i64, "currency": "CNY"
		});
		let thscodes = "600519.SH,000858.SZ";

		let mut income_record = metadata.clone();
		income_record["operating_income"] = serde_json::json!(1000);
		income_record["basic_eps"] = serde_json::Value::Null;
		let (base_url, server) = spawn_server(batch_response(
			serde_json::json!({}),
			"600519.SH",
			"000858.SZ",
			income_record,
		));
		let income = client_for(base_url)
			.income_statements_batch(types::IncomeStatementsBatchRequest {
				thscodes: thscodes.into(),
				period: types::FinancialPeriod::Annual,
				limit: Some(4),
				start: None,
				end: None,
			})
			.await
			.unwrap();
		assert!(server.join().unwrap().starts_with(
			"GET /api/a-share/financials/income-statements-batch?thscodes=600519.SH%2C000858.SZ&period=annual&limit=4 HTTP/1.1\r\n"
		));
		assert_eq!(income.item[0].item[0].operating_income, Some(1000.0));
		assert_eq!(income.item[0].item[0].basic_eps, None);
		assert_eq!(income.item[0].item[0].metadata.thscode, "600519.SH");
		assert_eq!(income.item[1].thscode, "000858.SZ");
		assert_eq!(income.item[1].timestamp, None);
		assert!(income.item[1].item.is_empty());

		let mut balance_record = metadata.clone();
		balance_record["assets_total"] = serde_json::json!(2000);
		let (base_url, server) = spawn_server(batch_response(
			serde_json::json!({}),
			"600519.SH",
			"000858.SZ",
			balance_record,
		));
		let balance = client_for(base_url)
			.balance_sheets_batch(types::BalanceSheetsBatchRequest {
				thscodes: thscodes.into(),
				period: types::FinancialPeriod::Annual,
				limit: None,
				start: Some(1_735_660_800_000),
				end: Some(1_767_196_800_000),
			})
			.await
			.unwrap();
		assert!(server.join().unwrap().starts_with(
			"GET /api/a-share/financials/balance-sheets-batch?thscodes=600519.SH%2C000858.SZ&period=annual&start=1735660800000&end=1767196800000 HTTP/1.1\r\n"
		));
		assert_eq!(balance.item[0].item[0].assets_total, Some(2000.0));
		assert_eq!(balance.item[1].timestamp, None);
		assert!(balance.item[1].item.is_empty());

		let mut cash_flow_record = metadata;
		cash_flow_record["invest_cash_flow_net"] = serde_json::json!(-3000);
		let (base_url, server) = spawn_server(batch_response(
			serde_json::json!({}),
			"600519.SH",
			"000858.SZ",
			cash_flow_record,
		));
		let cash_flow = client_for(base_url)
			.cash_flow_statements_batch(types::CashFlowStatementsBatchRequest {
				thscodes: thscodes.into(),
				period: types::FinancialPeriod::Annual,
				limit: None,
				start: None,
				end: None,
			})
			.await
			.unwrap();
		assert!(server.join().unwrap().starts_with(
			"GET /api/a-share/financials/cash-flow-statements-batch?thscodes=600519.SH%2C000858.SZ&period=annual HTTP/1.1\r\n"
		));
		assert_eq!(cash_flow.item[0].item[0].invest_cash_flow_net, Some(-3000.0));
		assert_eq!(cash_flow.item[1].timestamp, None);
		assert!(cash_flow.item[1].item.is_empty());
	}

	#[tokio::test]
	async fn historical_batch_returns_the_server_error_for_too_many_code_items() {
		let response = serde_json::json!({
			"code": 1003,
			"message": "at most 10 raw codes",
			"request_id": "batch-limit",
			"data": null
		});
		let (base_url, server) = spawn_server(response.to_string());
		let thscodes = ["600519.SH"; 11].join(",");
		let error = client_for(base_url)
			.a_share_prices_historical_batch(types::ASharePricesHistoricalBatchRequest {
				thscodes,
				interval: types::ASharePricesHistoricalBatchInterval::Week1,
				start: 1_735_660_800_000,
				end: 1_767_196_800_000,
				adjust: None,
			})
			.await
			.unwrap_err();
		let request = server.join().unwrap();
		assert!(request.contains(&["600519.SH"; 11].join("%2C")));
		assert!(request.contains("&interval=1w&"));
		assert!(!request.contains("&adjust="));
		assert!(error.to_string().contains("code=1003"));
		assert!(error.to_string().contains("request_id=batch-limit"));
	}

	#[tokio::test]
	async fn ticker_list_sends_documented_query_and_api_key() {
		let response_body = r#"{
			"code": 0,
			"message": "success",
			"request_id": "request-id",
			"data": {
				"timestamp": 1716105600000,
				"item": [{
					"thscode": "600519.SH",
					"ticker": "600519",
					"name": "Moutai",
					"exchange": "SH",
					"asset_type": "a-share",
					"currency": "CNY"
				}]
			}
		}"#
		.to_string();
		let (base_url, server) = spawn_server(response_body);
		let client = client_for(base_url);

		let response = client
			.ticker_list(types::TickerListRequest {
				asset_type: Some(types::TickerAssetType::AShare),
				limit: Some(25),
				offset: Some(50),
			})
			.await
			.unwrap();
		let request = server.join().unwrap();

		assert_eq!(response.item[0].thscode, "600519.SH");
		assert!(request.starts_with(
			"GET /api/meta/tickers/list?asset_type=a-share&limit=25&offset=50 HTTP/1.1\r\n"
		));
		assert!(request.to_ascii_lowercase().contains("x-api-key: test-api-key\r\n"));
	}

	#[tokio::test]
	async fn ticker_queries_send_filters_and_accept_a_mixed_asset_list() {
		let data = serde_json::json!({
			"timestamp": 1716105600000_i64,
			"item": [
				{
					"thscode": "510300.SH",
					"ticker": "510300",
					"name": "ETF",
					"exchange": "SH",
					"asset_type": "fund-etf",
					"currency": "CNY",
					"list_date": "2012-05-28",
					"end_date": null
				},
				{
					"thscode": "IF2612.CFE",
					"ticker": "IF2612",
					"name": "Future",
					"exchange": "CFFEX",
					"asset_type": "futures",
					"currency": "CNY",
					"end_date": "2026-12-18",
					"last_trade_date": "2026-12-18",
					"last_delivery_date": "2026-12-18"
				}
			]
		});
		let body = serde_json::json!({
			"code": 0,
			"message": "success",
			"request_id": "request-id",
			"data": data
		})
		.to_string();
		let (base_url, server) = spawn_server(body.clone());
		let response = client_for(base_url)
			.ticker_list_with_filters(types::TickerListQuery {
				asset_types: vec![types::TickerAssetType::FundEtf, types::TickerAssetType::Futures],
				limit: Some(25),
				offset: Some(50),
			})
			.await
			.unwrap();
		assert!(server.join().unwrap().starts_with(
			"GET /api/meta/tickers/list?asset_type=fund-etf%2Cfutures&limit=25&offset=50 HTTP/1.1\r\n"
		));
		let etf = &response.item[0];
		assert_eq!(etf.asset_type, types::TickerAssetType::FundEtf);
		assert_eq!(etf.list_date.as_deref(), Some("2012-05-28"));
		assert_eq!(etf.end_date, None);
		assert_eq!(etf.last_delivery_date, None);
		let future = &response.item[1];
		assert_eq!(future.asset_type, types::TickerAssetType::Futures);
		assert_eq!(future.end_date.as_deref(), Some("2026-12-18"));
		assert_eq!(future.last_trade_date.as_deref(), Some("2026-12-18"));
		assert_eq!(future.last_delivery_date.as_deref(), Some("2026-12-18"));

		let (base_url, server) = spawn_server(body);
		client_for(base_url)
			.ticker_search_with_filters(types::TickerSearchQuery {
				q: "IF".into(),
				exchange: Some("CFFEX".into()),
				asset_types: vec![types::TickerAssetType::Futures, types::TickerAssetType::Options],
				limit: None,
			})
			.await
			.unwrap();
		assert!(server.join().unwrap().starts_with(
			"GET /api/meta/tickers/search?q=IF&exchange=CFFEX&asset_type=futures%2Coptions HTTP/1.1\r\n"
		));
	}

	#[tokio::test]
	async fn trading_days_supports_default_and_explicit_ranges() {
		let body = r#"{
			"code": 0,
			"message": "success",
			"request_id": "request-id",
			"data": { "timestamp": 1716105600000, "item": [] }
		}"#;
		let (base_url, server) = spawn_server(body.to_string());
		client_for(base_url).trading_days().await.unwrap();
		assert!(
			server
				.join()
				.unwrap()
				.starts_with("GET /api/a-share/calendar/trading-days HTTP/1.1\r\n")
		);

		let (base_url, server) = spawn_server(body.to_string());
		let response = client_for(base_url)
			.trading_days_in_range(types::TradingDaysRangeRequest {
				start_date: "20260501".into(),
				end_date: "20260501".into(),
			})
			.await
			.unwrap();
		assert!(response.item.is_empty());
		assert!(server.join().unwrap().starts_with(
			"GET /api/a-share/calendar/trading-days?start_date=20260501&end_date=20260501 HTTP/1.1\r\n"
		));
	}

	#[tokio::test]
	async fn valuation_snapshot_sends_documented_query_and_deserializes_response() {
		let response_body = r#"{
			"code": 0,
			"message": "success",
			"request_id": "request-id",
			"data": {
				"timestamp": 1784736000000,
				"total": 1,
				"item": [{
					"thscode": "600519.SH",
					"ticker": "600519",
					"name": "Moutai",
					"pe_ttm": 21.3567,
					"pe_mrq": 20.8841,
					"pb_mrq": null,
					"ps_ttm": 10.3284,
					"pcf_ttm": 19.7716
				}]
			}
		}"#
		.to_string();
		let (base_url, server) = spawn_server(response_body);
		let client = client_for(base_url);

		let response = client
			.a_share_valuations_snapshot(types::AShareValuationsSnapshotRequest {
				thscodes: "600519.SH,000001.SZ".to_string(),
			})
			.await
			.unwrap();
		let request = server.join().unwrap();

		assert_eq!(response.item[0].pe_ttm, Some(21.3567));
		assert_eq!(response.item[0].pb_mrq, None);
		assert!(request.starts_with(
			"GET /api/a-share/valuations/snapshot?thscodes=600519.SH%2C000001.SZ HTTP/1.1\r\n"
		));
		assert!(request.to_ascii_lowercase().contains("x-api-key: test-api-key\r\n"));
	}

	#[tokio::test]
	async fn ticker_list_returns_context_for_api_business_errors() {
		let response_body = r#"{
			"code": 1001,
			"message": "missing parameter",
			"request_id": "request-id",
			"data": { "timestamp": 1716105600000, "item": [] }
		}"#
		.to_string();
		let (base_url, server) = spawn_server(response_body);
		let client = client_for(base_url);

		let error = client
			.ticker_list(types::TickerListRequest { asset_type: None, limit: None, offset: None })
			.await
			.unwrap_err();
		let request = server.join().unwrap();
		let message = error.to_string();

		assert!(request.starts_with("GET /api/meta/tickers/list HTTP/1.1\r\n"));
		assert!(message.contains("path=api/meta/tickers/list"));
		assert!(message.contains("code=1001"));
		assert!(message.contains("request_id=request-id"));
	}

	#[tokio::test]
	async fn ticker_list_rejects_success_response_without_business_data() {
		let response_body = r#"{
			"code": 0,
			"message": "success",
			"request_id": "request-id",
			"data": null
		}"#
		.to_string();
		let (base_url, server) = spawn_server(response_body);
		let client = client_for(base_url);

		let error = client
			.ticker_list(types::TickerListRequest { asset_type: None, limit: None, offset: None })
			.await
			.unwrap_err();
		server.join().unwrap();

		assert_eq!(error.to_string(), "API response missing data: path=api/meta/tickers/list");
	}
}
