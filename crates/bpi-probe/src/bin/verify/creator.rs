use super::*;
use bpi_rs::{
    creativecenter::{TagContext, TitleKind, TopicRecommendationParams},
    video::action::VideoCoinStatusParams,
};
impl Scan {
    pub async fn creator(&mut self, cli: &BpiClient, state: &State) -> BpiResult<()> {
        let cc = cli.creativecenter();
        let title = "Rust 开发工具使用教程";
        self.one(
            "creativecenter.publishing.upload_templates",
            cc.upload_templates(),
        )
        .await?;
        self.one(
            "creativecenter.publishing.submission_categories",
            cc.submission_categories(),
        )
        .await?;
        self.one(
            "creativecenter.checks.submission_permissions",
            cc.submission_permissions(),
        )
        .await?;
        let opt = self
            .one(
                "creativecenter.checks.submission_options",
                cc.submission_options(),
            )
            .await?;
        self.one("creativecenter.publishing.check_tag", cc.check_tag("科技"))
            .await?;
        self.one(
            "creativecenter.publishing.recommend_tags",
            cc.recommend_tags(title, 122),
        )
        .await?;
        self.one(
            "creativecenter.checks.precheck_title",
            cc.precheck_title(title, TitleKind::Archive),
        )
        .await?;
        self.one(
            "creativecenter.checks.recommend_topics",
            cc.recommend_topics(TopicRecommendationParams::new(title, 122)),
        )
        .await?;
        let topics = self
            .one(
                "creativecenter.publishing.search_topics",
                cc.search_topics("AI工具", 0, 10),
            )
            .await?;
        if let Some(id) = topics.and_then(|s| s.topics.first().map(|t| t.id)) {
            self.one("creativecenter.checks.topic_info", cc.topic_info(id))
                .await?;
            self.one("creativecenter.checks.topic_mission", cc.topic_mission(id))
                .await?;
            self.one(
                "creativecenter.checks.check_topic_partition",
                cc.check_topic_partition(id, 122),
            )
            .await?;
        } else {
            for n in ["topic_info", "topic_mission", "check_topic_partition"] {
                self.skip(&format!("creativecenter.checks.{n}"))
            }
        }
        if let Some(b) = state.bv.as_ref() {
            self.one(
                "creativecenter.publishing.editable_archive",
                cc.editable_archive(b),
            )
            .await?;
        } else {
            self.skip("creativecenter.publishing.editable_archive")
        }
        let drafts = self
            .one("creativecenter.drafts.drafts", cc.drafts())
            .await?;
        let draft = if let Some(id) = drafts.and_then(|s| s.first().map(|d| d.id)) {
            self.one("creativecenter.drafts.draft", cc.draft(id))
                .await?
        } else {
            self.skip("creativecenter.drafts.draft");
            None
        };
        if let Some(((cid, file), source)) = draft
            .as_ref()
            .and_then(|d| d.cid().zip(d.filename()))
            .zip(opt.and_then(|o| o.aicover_chain))
        {
            self.one(
                "creativecenter.media.ai_cover_status",
                cc.ai_cover_status(cid, file, source),
            )
            .await?;
        } else {
            self.skip("creativecenter.media.ai_cover_status")
        }
        if let Some(id) = state.remark {
            self.one("electric.remark_detail", cli.electric().remark_detail(id))
                .await?;
        } else {
            self.skip("electric.remark_detail")
        }
        self.one(
            "video.coin_status",
            cli.video()
                .coin_status(VideoCoinStatusParams::from_aid(170001)?),
        )
        .await?;
        if let Some(file) = draft.as_ref().and_then(|d| d.filename()) {
            self.one(
                "creativecenter.media.predict_partitions",
                cc.predict_partitions(title, file, None),
            )
            .await?;
        } else {
            self.skip("creativecenter.media.predict_partitions")
        }
        self.one("creativecenter.upload_lines", cc.upload_lines())
            .await?;
        self.one(
            "creativecenter.checks.recommend_tags_with_context",
            cc.recommend_tags_with_context(
                title,
                122,
                TagContext {
                    description: Some("编译示例项目"),
                    filename: None,
                    upload_id: None,
                    cover_url: None,
                },
            ),
        )
        .await?;
        Ok(())
    }
}
