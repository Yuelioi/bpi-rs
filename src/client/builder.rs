use super::*;
use std::time::Duration;
/// 在构造前配置 [`BpiClient`]。
pub struct BpiClientBuilder {
    timeout: Duration,
    connect_timeout: Duration,
    user_agent: String,
    referer: String,
    origin: String,
    no_proxy: bool,
    proxies: Vec<reqwest::Proxy>,
    cookie: Option<String>,
    account: Option<Account>,
    reqwest_client: Option<Client>,
}

impl fmt::Debug for BpiClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BpiClientBuilder")
            .field("timeout", &self.timeout)
            .field("connect_timeout", &self.connect_timeout)
            .field("no_proxy", &self.no_proxy)
            .field("proxy_count", &self.proxies.len())
            .field("has_cookie", &self.cookie.is_some())
            .field("has_account", &self.account.is_some())
            .field("has_custom_reqwest_client", &self.reqwest_client.is_some())
            .finish_non_exhaustive()
    }
}

impl Default for BpiClientBuilder {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            connect_timeout: Duration::from_secs(10),
            user_agent: DEFAULT_USER_AGENT.to_string(),
            referer: DEFAULT_REFERER.to_string(),
            origin: DEFAULT_ORIGIN.to_string(),
            no_proxy: true,
            proxies: Vec::new(),
            cookie: None,
            account: None,
            reqwest_client: None,
        }
    }
}

impl BpiClientBuilder {
    /// 设置请求总超时时间。
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// 设置 TCP 连接超时时间。
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// 设置 [`BpiClient::get`] 和 [`BpiClient::post`] 使用的默认 user-agent。
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// 设置 [`BpiClient::get`] 和 [`BpiClient::post`] 使用的默认 referer 请求头。
    pub fn referer(mut self, referer: impl Into<String>) -> Self {
        self.referer = referer.into();
        self
    }

    /// 设置 [`BpiClient::get`] 和 [`BpiClient::post`] 使用的默认 origin 请求头。
    pub fn origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = origin.into();
        self
    }

    /// 控制 reqwest 是否绕过系统代理。
    pub fn no_proxy(mut self, enabled: bool) -> Self {
        self.no_proxy = enabled;
        self
    }

    /// 向 reqwest client builder 添加显式代理。
    pub fn proxy(mut self, proxy: reqwest::Proxy) -> Self {
        self.proxies.push(proxy);
        self
    }

    /// 从原始 Cookie 请求头字符串初始化客户端会话。
    pub fn cookie(mut self, cookie: impl Into<String>) -> Self {
        self.cookie = Some(cookie.into());
        self
    }

    /// 从结构化账号值初始化客户端会话。
    pub fn account(mut self, account: Account) -> Self {
        self.account = Some(account);
        self
    }

    /// 使用外部配置的 reqwest 客户端。调用方负责它的代理、重定向、Cookie 与重试策略。
    /// 原始压缩弹幕仍使用单独的连接池及本构建器的超时和代理设置。
    pub fn reqwest_client(mut self, client: Client) -> Self {
        self.reqwest_client = Some(client);
        self
    }

    /// 构建客户端，不读取文件、不初始化全局日志，也不使用共享状态。
    pub fn build(self) -> BpiResult<BpiClient> {
        let session = match (&self.account, &self.cookie) {
            (Some(account), _) => Session::from_account(account.clone())?,
            (None, Some(raw)) => Session::from_cookie(raw)?,
            _ => Session::default(),
        };
        #[cfg(feature = "danmaku")]
        let raw_transport = ReqwestTransport::new(self.http_client(false)?);
        let client = match self.reqwest_client {
            Some(client) => client,
            None => self.http_client(true)?,
        };
        Ok(BpiClient {
            transport: ReqwestTransport::new(client),
            #[cfg(feature = "danmaku")]
            raw_transport,
            session: Mutex::new(Arc::new(session)),
            user_agent: validate_header("user_agent", &self.user_agent)?,
            referer: validate_header("referer", &self.referer)?,
            origin: validate_header("origin", &self.origin)?,

            wbi_key_cache: WbiKeyCache::default(),
        })
    }

    fn http_client(&self, decompress: bool) -> Result<Client, BpiError> {
        let mut builder = Client::builder()
            .timeout(self.timeout)
            .connect_timeout(self.connect_timeout)
            .gzip(decompress)
            .deflate(decompress)
            .brotli(decompress)
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never());
        if self.no_proxy {
            builder = builder.no_proxy();
        }
        for proxy in &self.proxies {
            builder = builder.proxy(proxy.clone());
        }
        Ok(builder.build()?)
    }
}

fn validate_header(field: &'static str, value: &str) -> Result<HeaderValue, BpiError> {
    HeaderValue::from_str(value)
        .map_err(|_| BpiError::invalid_parameter(field, "invalid header value"))
}
