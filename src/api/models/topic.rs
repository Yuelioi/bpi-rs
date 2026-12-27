//! 话题搜索、详情及话题页动态卡片。

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct TopicSearch {
    pub topic_items: Option<Vec<Topic>>,
    pub page_info: Page,
    pub has_create_jurisdiction: Option<bool>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Page {
    pub has_more: bool,
    pub offset: u64,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Topic {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub discuss: Option<u64>,
    pub view: Option<u64>,
    pub dynamics: Option<u64>,
    pub fav: Option<u64>,
    pub ctime: Option<i64>,
    pub share_url: Option<String>,
    pub jump_url: Option<String>,
    pub share_pic: Option<String>,
    pub stat_desc: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct TopicDetail {
    pub top_details: TopDetails,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct TopDetails {
    pub topic_item: Topic,
    pub topic_creator: Option<Creator>,
    pub has_create_jurisdiction: Option<bool>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Creator {
    pub uid: u64,
    pub name: String,
    pub face: String,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Cards {
    pub topic_card_list: CardList,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct CardList {
    pub has_more: bool,
    pub offset: String,
    pub items: Option<Vec<Card>>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Card {
    pub topic_type: String,
    pub dynamic_card_item: Option<DynamicCard>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct DynamicCard {
    pub id_str: String,
    pub r#type: String,
    pub visible: Option<bool>,
    pub topic_id: Option<u64>,
}

#[derive(Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Recommendations {
    pub topic_items: Vec<Topic>,
}
