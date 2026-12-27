//! 演出购票。价格按接口最小货币单位传递，时间为 Unix 秒。仅查询项目不下单。

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub cover: String,
    pub description: Option<String>,
    pub show_date: Option<String>,
    pub refund_desc: Option<String>,
    pub ticket_desc: Option<String>,
    pub start_time: i64,
    pub end_time: i64,
    pub price_low: u64,
    pub price_high: u64,
    pub sale_flag: Option<String>,
    pub sale_start: Option<i64>,
    pub sale_end: Option<i64>,
    pub venue_id: Option<u64>,
    pub venue_info: Option<Venue>,
    pub screen_list: Vec<Screen>,
    pub guests: Option<Vec<Guest>>,
    pub has_eticket: Option<bool>,
    pub has_paper_ticket: Option<bool>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Venue {
    pub id: u64,
    pub name: String,
    pub province_name: Option<String>,
    pub city_name: Option<String>,
    pub district_name: Option<String>,
    pub address_detail: Option<String>,
    pub traffic: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Screen {
    pub id: u64,
    pub name: String,
    pub start_time: i64,
    pub show_date: Option<String>,
    pub sale_start: Option<i64>,
    pub sale_end: Option<i64>,
    pub clickable: Option<bool>,
    pub ticket_list: Option<Vec<Ticket>>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Ticket {
    pub id: u64,
    pub price: u64,
    pub desc: String,
    pub project_id: Option<u64>,
    pub num: Option<u64>,
    pub is_sale: Option<i64>,
    pub is_refund: Option<i64>,
    pub less_lv: Option<i64>,
    pub clickable: Option<bool>,
    pub anonymous_buy: Option<bool>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Guest {
    pub id: u64,
    pub name: String,
    pub guest_id: Option<u64>,
    pub uid: Option<u64>,
    pub description: Option<String>,
    pub guest_img: Option<String>,
}

#[derive(Deserialize)]
#[non_exhaustive]
pub struct BuyerList {
    pub max_limit: u64,
    pub list: Option<Vec<Buyer>>,
}

#[derive(Deserialize)]
#[non_exhaustive]
pub struct Buyer {
    pub id: u64,
    pub name: Option<String>,
    pub tel: Option<String>,
    pub personal_id: Option<String>,
    pub id_type: Option<i64>,
}

#[derive(Deserialize)]
#[non_exhaustive]
pub struct OrderToken {
    pub token: String,
    pub token_available_time: Option<i64>,
}

#[derive(Deserialize)]
#[non_exhaustive]
pub struct Order {
    pub order_id: u64,
    pub order_id_str: Option<String>,
    pub pay_money: Option<u64>,
    pub total_money: Option<u64>,
    pub expire_time: Option<i64>,
}
