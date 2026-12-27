//! 旧地址的契约结果与当前业务方法分开保留。已知公开样例须有实际内容。
use super::*;
use bpi_rs::{
    api::services::{Page, TopicOrder},
    dynamic::DynamicPicsParams,
    ids::{Aid, Cid, DynamicId, Mid},
    video::VideoViewParams,
    video_ranking::VideoRegionDynamicParams,
};
use std::num::NonZeroU32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Current {
    Playlist,
    Stats,
    Snapshot,
    Gifts,
    Region,
    Score,
    Articles,
    Album,
    Pictures,
    Feed,
    Search,
    Latest,
    Hot,
}
use Current::*;

impl Current {
    const ALL: [Self; 13] = [
        Playlist, Stats, Snapshot, Gifts, Region, Score, Articles, Album, Pictures, Feed, Search,
        Latest, Hot,
    ];
    fn name(self) -> &'static str {
        match self {
            Playlist => "current.audio.playlist",
            Stats => "current.video.stats",
            Snapshot => "current.video.snapshot",
            Gifts => "current.live.gift_types",
            Region => "current.video_ranking.region_dynamic",
            Score => "current.game.score",
            Articles => "current.user.articles",
            Album => "current.user.album",
            Pictures => "current.dynamic.pictures",
            Feed => "current.dynamic.space_feed",
            Search => "current.topic.search",
            Latest => "current.topic.latest",
            Hot => "current.topic.hot",
        }
    }
    fn requires(self) -> Option<Current> {
        match self {
            Latest | Hot => Some(Search),
            Pictures => Some(Album),
            _ => None,
        }
    }
    pub fn plan(filter: Option<&str>) -> Result<Vec<Current>, &'static str> {
        let Some(spec) = filter else {
            return Ok(Self::ALL.to_vec());
        };
        let mut names = BTreeSet::new();
        for name in spec.split(',') {
            if !Self::ALL.iter().any(|c| c.name() == name) || !names.insert(name) {
                return Err("未知或重复的业务只读方法");
            }
        }
        let requested = |c: &Current| names.contains(c.name());
        let deps: Vec<_> = Self::ALL
            .into_iter()
            .filter(requested)
            .filter_map(Self::requires)
            .collect();
        Ok(Self::ALL
            .into_iter()
            .filter(|c| requested(c) || deps.contains(c))
            .collect())
    }
}

fn expect_content(present: bool) -> BpiResult<()> {
    present.then_some(()).ok_or(BpiError::MissingData)
}

impl Scan {
    pub async fn current(&mut self, cli: &BpiClient, plan: &[Current]) -> BpiResult<()> {
        let aid = Aid::new(170001)?;
        let cid = Cid::new(279786)?;
        let mid = Mid::new(2)?;
        let page = Page::new(1, 5)?;
        let mut topic = None;
        let mut picture_id: Option<DynamicId> = None;
        for &test in plan {
            if (matches!(test, Latest | Hot) && topic.is_none())
                || (test == Pictures && picture_id.is_none())
            {
                self.skip(test.name());
                continue;
            }
            self.one(test.name(), async {
                match test {
                    Playlist => {
                        let playlist = cli.audio().playlist(10627).await?;
                        expect_content(
                            playlist.menu.menu_id == 10627
                                && !playlist.songs.is_empty()
                                && playlist.menu.song_num == playlist.songs.len() as u64
                                && playlist
                                    .songs
                                    .iter()
                                    .all(|song| song.song_id > 0 && !song.title.is_empty()),
                        )
                    }
                    Stats => {
                        let stat = cli.video().stats(VideoViewParams::from_aid(aid)).await?;
                        expect_content(stat.aid == aid)
                    }
                    Snapshot => {
                        let shots = cli
                            .video()
                            .snapshot(VideoViewParams::from_aid(aid), cid)
                            .await?;
                        expect_content(
                            !shots.image.is_empty() && shots.index.is_some_and(|v| !v.is_empty()),
                        )
                    }
                    Gifts => {
                        let gifts = cli.live().gift_types().await?;
                        expect_content(
                            gifts
                                .iter()
                                .any(|item| item.gift_id > 0 && !item.gift_name.is_empty()),
                        )
                    }
                    Region => {
                        let params = VideoRegionDynamicParams::new(1)?
                            .with_page(1)?
                            .with_page_size(3)?;
                        let list = cli.video_ranking().region_dynamic(params).await?;
                        expect_content(!list.archives.is_empty() && list.page.num == 1)
                    }
                    Score => {
                        let grade = cli.game(94)?.score().await?.grade;
                        expect_content(grade.is_finite() && grade >= 0.0)
                    }
                    Articles => {
                        let articles = cli.user().articles(mid, page).await?;
                        expect_content(articles.articles.is_some_and(|v| !v.is_empty()))
                    }
                    Album => {
                        let album = cli.user().album(mid, page).await?;
                        let post = album
                            .items
                            .into_iter()
                            .find(|row| !row.pictures.is_empty() && row.dyn_id.is_some())
                            .ok_or(BpiError::MissingData)?;
                        picture_id = post.dyn_id.map(DynamicId::new).transpose()?;
                        Ok(())
                    }
                    Pictures => {
                        let params =
                            DynamicPicsParams::new(picture_id.take().ok_or(BpiError::MissingData)?);
                        let pictures = cli.dynamic().pics(params).await?;
                        expect_content(
                            pictures
                                .iter()
                                .any(|p| !p.src.is_empty() && p.width > 0 && p.height > 0),
                        )
                    }
                    Feed => {
                        let posts = cli.dynamic().space_feed(mid, None).await?;
                        expect_content(!posts.items.is_empty())
                    }
                    Search => {
                        topic = cli
                            .search_topics("编程", page)
                            .await?
                            .topic_items
                            .into_iter()
                            .flatten()
                            .find(|t| t.id > 0 && !t.name.is_empty())
                            .map(|t| t.id);
                        expect_content(topic.is_some())
                    }
                    Latest | Hot => {
                        let order = if test == Latest {
                            TopicOrder::Latest
                        } else {
                            TopicOrder::Hot
                        };
                        let data = cli
                            .topic(topic.ok_or(BpiError::MissingData)?)?
                            .cards(order, NonZeroU32::new(5).unwrap(), None)
                            .await?;
                        expect_content(data.items.is_some_and(|rows| {
                            rows.iter().any(|card| {
                                card.dynamic_card_item
                                    .as_ref()
                                    .is_some_and(|i| !i.id_str.is_empty())
                            })
                        }))
                    }
                }
            })
            .await?;
        }
        Ok(())
    }
}

#[test]
fn current_methods_run_only_the_selected_checks_and_dependencies() {
    assert_eq!(
        Current::plan(Some("current.topic.latest,current.topic.hot")).unwrap(),
        [Search, Latest, Hot]
    );
    assert_eq!(
        Current::plan(Some("current.dynamic.pictures")).unwrap(),
        [Album, Pictures]
    );
    assert!(Current::plan(Some("current.live.gift_types,current.live.gift_types")).is_err());
    assert!(Current::plan(Some("vote.CREATE")).is_err());
}
