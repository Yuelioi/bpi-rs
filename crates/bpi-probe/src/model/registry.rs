//! 契约里的模型名与 SDK 解码器一一对应。同名类型使用带模块路径的名称。
use super::{binary, hotwords, optional, required};
use bpi_rs::{
    BpiError, BpiResult, activity, article, audio, bangumi, cheese, clientinfo, comment,
    creativecenter, danmaku, dynamic, electric, fav, historytoview, live, login, manga, message,
    misc, note, opus, search, user, video, video_ranking, vip, wallet, web_widget,
};

type Decoder = fn(&[u8]) -> BpiResult<()>;

pub(super) fn decoder(model: &str) -> BpiResult<Decoder> {
    Ok(match model {
        "String" => required::<String>,
        "bool" => required::<bool>,
        "i32" => required::<i32>,

        "ActivityInfoData" => required::<activity::info::ActivityInfoData>,
        "ActivityListData" => required::<activity::list::ActivityListData>,

        "ArticleInfoData" => required::<article::info::ArticleInfoData>,
        "ArticleViewData" => required::<article::view::ArticleViewData>,
        "ArticlesData" => required::<article::articles::ArticlesData>,
        "CardData" => required::<article::card::CardData>,

        "AudioCollectionsListData" => required::<audio::music_list::AudioCollectionsListData>,
        "AudioHotMenuData" => required::<audio::music_list::AudioHotMenuData>,
        "AudioInfoData" => required::<audio::info::AudioInfoData>,
        "AudioRankDetailData" => required::<audio::rank::AudioRankDetailData>,
        "AudioRankMenuData" => required::<audio::music_list::AudioRankMenuData>,
        "AudioRankMusicListData" => required::<audio::rank::AudioRankMusicListData>,
        "AudioRankPeriodData" => required::<audio::rank::AudioRankPeriodData>,
        "AudioStatusNumberData" => required::<audio::status_number::AudioStatusNumberData>,
        "AudioStreamUrlData" => required::<audio::musicstream_url::AudioStreamUrlData>,
        "AudioStreamUrlWebData" => required::<audio::musicstream_url::AudioStreamUrlWebData>,
        "Option<AudioCollection>" => optional::<audio::music_list::AudioCollection>,
        "Vec<AudioMemberType>" => required::<Vec<audio::info::AudioMemberType>>,
        "Vec<AudioTag>" => required::<Vec<audio::info::AudioTag>>,

        "BangumiDetailResult" => required::<bangumi::info::BangumiDetailResult>,
        "BangumiInfoResult" => required::<bangumi::info::BangumiInfoResult>,
        "BangumiSectionResult" => required::<bangumi::info::BangumiSectionResult>,
        "BangumiVideoStreamData" => required::<bangumi::videostream_url::BangumiVideoStreamData>,
        "Vec<BangumiTimelineDay>" => required::<Vec<bangumi::timeline::BangumiTimelineDay>>,

        "CourseEpList" => required::<cheese::info::CourseEpList>,
        "CourseInfo" => required::<cheese::info::CourseInfo>,
        "CourseVideoStreamData" => required::<cheese::videostream_url::CourseVideoStreamData>,

        "IpInfo" => required::<clientinfo::ip::IpInfo>,

        "CommentListData" => required::<comment::list::CommentListData>,
        "CountData" => required::<comment::list::CountData>,
        "Option<HotCommentData>" => optional::<comment::list::HotCommentData>,

        "ArchiveCompareData" => required::<creativecenter::statistics_data::ArchiveCompareData>,
        "ArchiveVideosData" => required::<creativecenter::videos::ArchiveVideosData>,
        "ElectromagneticInfo" => required::<creativecenter::railgun::ElectromagneticInfo>,
        "Option<PlaySourceData>" => optional::<creativecenter::statistics_data::PlaySourceData>,
        "Option<Vec<ArticleTrendItem>>" => {
            optional::<Vec<creativecenter::statistics_data::ArticleTrendItem>>
        }
        "SeasonByAidData" => required::<creativecenter::season::aid::SeasonByAidData>,
        "SeasonListData" => required::<creativecenter::season::list::SeasonListData>,
        "SeasonSectionEpisodesData" => {
            required::<creativecenter::season::section::SeasonSectionEpisodesData>
        }
        "SpArchivesData" => required::<creativecenter::videos::SpArchivesData>,
        "UpArticleStatData" => required::<creativecenter::statistics_data::UpArticleStatData>,
        "UpStatData" => required::<creativecenter::statistics_data::UpStatData>,
        "Vec<VideoTrendItem>" => required::<Vec<creativecenter::statistics_data::VideoTrendItem>>,
        "ViewerData" => required::<creativecenter::statistics_data::ViewerData>,
        "creativecenter::season::SeasonInfoData" => {
            required::<creativecenter::season::SeasonInfoData>
        }

        "DanmakuAdvState" => required::<danmaku::action::DanmakuAdvState>,
        "DanmakuXml" => binary::danmaku_xml,
        "DanmakuSegment" => binary::segment,
        "DanmakuView" => binary::view,
        "Option<Vec<String>>" => optional::<Vec<String>>,
        "ThumbupStatsMap" => required::<danmaku::thumbup::ThumbupStatsMap>,
        "Vec<String>" => required::<Vec<String>>,
        "bytes" => binary::raw,

        "DynUpUsersData" => required::<dynamic::content::DynUpUsersData>,
        "DynamicAllData" => required::<dynamic::all::DynamicAllData>,
        "DynamicBannerData" => required::<dynamic::banner::DynamicBannerData>,
        "DynamicDetailData" => required::<dynamic::detail::DynamicDetailData>,
        "DynamicForwardData" => required::<dynamic::detail::DynamicForwardData>,
        "DynamicForwardInfoData" => required::<dynamic::detail::DynamicForwardInfoData>,
        "DynamicLotteryData" => required::<dynamic::detail::DynamicLotteryData>,
        "DynamicNavData" => required::<dynamic::nav::DynamicNavData>,
        "DynamicReactionData" => required::<dynamic::detail::DynamicReactionData>,
        "DynamicUpdateData" => required::<dynamic::all::DynamicUpdateData>,
        "LiveUsersData" => required::<dynamic::content::LiveUsersData>,
        "RecentUpData" => required::<dynamic::get_dynamic_detail::RecentUpData>,
        "Vec<DynamicPic>" => required::<Vec<dynamic::detail::DynamicPic>>,

        "ChargeFollowInfo" => required::<electric::monthly::ChargeFollowInfo>,
        "ChargeMonthUpData" => required::<electric::charge_list::ChargeMonthUpData>,
        "ChargeRecordData" => required::<electric::monthly::ChargeRecordData>,
        "ElecRankData" => required::<electric::charge_list::ElecRankData>,
        "ElecRemarkList" => required::<electric::charge_msg::ElecRemarkList>,
        "MemberRankData" => required::<electric::monthly::MemberRankData>,
        "RechargeData" => required::<electric::charge_list::RechargeData>,
        "UpowerItemDetail" => required::<electric::monthly::UpowerItemDetail>,
        "VideoElecShowData" => required::<electric::charge_list::VideoElecShowData>,

        "CollectedFolderListData" => required::<fav::info::CollectedFolderListData>,
        "CreatedFolderListData" => required::<fav::info::CreatedFolderListData>,
        "FavFolderInfo" => required::<fav::info::FavFolderInfo>,
        "FavListDetailData" => required::<fav::list::FavListDetailData>,
        "Vec<FavResourceIdItem>" => required::<Vec<fav::list::FavResourceIdItem>>,
        "Vec<ResourceInfoItem>" => required::<Vec<fav::info::ResourceInfoItem>>,

        "HistoryListData" => required::<historytoview::history::HistoryListData>,
        "ToViewListData" => required::<historytoview::toview::ToViewListData>,

        "BannedUserListData" => required::<live::silent_user_manage::BannedUserListData>,
        "BlindGiftData" => required::<live::gift::BlindGiftData>,
        "EmoticonData" => required::<live::emoticons::EmoticonData>,
        "FollowUpLiveData" => required::<live::follow_up_live::FollowUpLiveData>,
        "GuardListData" => required::<live::guard::GuardListData>,
        "HeartBeatData" => required::<live::report::HeartBeatData>,
        "LiveDanmuInfoData" => required::<live::danmaku::LiveDanmuInfoData>,
        "LiveStreamData" => required::<live::live_stream::LiveStreamData>,
        "LiveWebListData" => required::<live::follow_up_live::LiveWebListData>,
        "LotteryInfoData" => required::<live::redpocket::LotteryInfoData>,
        "MyMedalsData" => required::<live::user::MyMedalsData>,
        "PcLiveVersionData" => required::<live::manage::PcLiveVersionData>,
        "RecommendData" => required::<live::recommend::RecommendData>,
        "ReplayListData" => required::<live::live_replay::ReplayListData>,
        "RoomGiftData" => required::<live::gift::RoomGiftData>,
        "RoomInfoData" => required::<live::info::RoomInfoData>,
        "ShieldKeywordListData" => required::<live::silent_user_manage::ShieldKeywordListData>,
        "SilentUserListData" => required::<live::silent_user_manage::SilentUserListData>,
        "Vec<GiftTypeItem>" => required::<Vec<live::live_bill::GiftTypeItem>>,
        "Vec<LiveParentArea>" => required::<Vec<live::live_area::LiveParentArea>>,

        "CheckQrCodeStatusData" => required::<login::login_action::qr::CheckQrCodeStatusData>,
        "GeetestData" => required::<login::login_action::captcha::GeetestData>,
        "GenerateQrCodeData" => required::<login::login_action::qr::GenerateQrCodeData>,
        "LoginAccountInfo" => required::<login::model::LoginAccountInfo>,
        "LoginCoinBalance" => required::<login::model::LoginCoinBalance>,
        "LoginDailyReward" => required::<login::model::LoginDailyReward>,
        "LoginLogData" => required::<login::login_notice::LoginLogData>,
        "LoginNav" => required::<login::model::LoginNav>,
        "LoginNoticeData" => required::<login::login_notice::LoginNoticeData>,
        "LoginStats" => required::<login::model::LoginStats>,
        "LoginTodayCoinExp" => required::<login::model::LoginTodayCoinExp>,
        "LoginVipInfo" => required::<login::model::LoginVipInfo>,

        "ClockInInfoData" => required::<manga::clockin::ClockInInfoData>,
        "CouponsData" => required::<manga::user::CouponsData>,
        "UserPointData" => required::<manga::point_shop::UserPointData>,
        "Vec<Product>" => required::<Vec<manga::point_shop::Product>>,
        "manga::season::SeasonInfoData" => required::<manga::season::SeasonInfoData>,

        "MessageSessionMessagesData" => required::<message::session::MessageSessionMessagesData>,
        "MessageSessionsData" => required::<message::session::MessageSessionsData>,
        "ReplyFeedData" => required::<message::msg::ReplyFeedData>,
        "SendMsgData" => required::<message::private_msg::SendMsgData>,
        "SingleUnreadData" => required::<message::private_msg::SingleUnreadData>,
        "UnreadCountData" => required::<message::msg::UnreadCountData>,

        "Buvid3Data" => required::<misc::buvid::Buvid3Data>,
        "BuvidData" => required::<misc::buvid::BuvidData>,
        "ShortLinkData" => required::<misc::b23tv::ShortLinkData>,
        "TicketData" => required::<misc::sign::bili_ticket::TicketData>,

        "NoteIsForbidData" => required::<note::info::NoteIsForbidData>,
        "NoteListArchiveData" => required::<note::list::NoteListArchiveData>,
        "PrivateNoteInfoData" => required::<note::info::PrivateNoteInfoData>,
        "PrivateNoteListData" => required::<note::list::PrivateNoteListData>,
        "PublicNoteInfoData" => required::<note::info::PublicNoteInfoData>,
        "PublicNoteListArchiveData" => required::<note::list::PublicNoteListArchiveData>,
        "PublicNoteListUserData" => required::<note::list::PublicNoteListUserData>,

        "SpaceData" => required::<opus::space::SpaceData>,

        "DefaultSearchData" => required::<search::hot::DefaultSearchData>,
        "HotWordDataResponse" => hotwords,
        "SearchData<LiveData>" => required::<search::SearchData<search::LiveData>>,
        "SearchData<Vec<Article>>" => required::<search::SearchData<Vec<search::Article>>>,
        "SearchData<Vec<Bangumi>>" => required::<search::SearchData<Vec<search::Bangumi>>>,
        "SearchData<Vec<BiliUser>>" => required::<search::SearchData<Vec<search::BiliUser>>>,
        "SearchData<Vec<LiveRoom>>" => required::<search::SearchData<Vec<search::LiveRoom>>>,
        "SearchData<Vec<LiveUser>>" => required::<search::SearchData<Vec<search::LiveUser>>>,
        "SearchData<Vec<Movie>>" => required::<search::SearchData<Vec<search::Movie>>>,
        "SearchData<Vec<Video>>" => required::<search::SearchData<Vec<search::Video>>>,
        "SearchSuggest" => required::<search::suggest::SearchSuggest>,

        "UserAlbumCount" => required::<user::model::UserAlbumCount>,
        "UserBangumiFollowList" => required::<user::model::UserBangumiFollowList>,
        "UserCardProfile" => required::<user::model::UserCardProfile>,
        "UserFollowers" => required::<user::model::UserFollowers>,
        "UserFollowings" => required::<user::model::UserFollowings>,
        "UserMedalWall" => required::<user::model::UserMedalWall>,
        "UserNameToUid" => required::<user::model::UserNameToUid>,
        "UserNavStat" => required::<user::model::UserNavStat>,
        "UserRelationStat" => required::<user::model::UserRelationStat>,
        "UserSpaceNotice" => required::<user::model::UserSpaceNotice>,
        "UserSpaceProfile" => required::<user::model::UserSpaceProfile>,
        "UserUpStat" => required::<user::model::UserUpStat>,
        "UserUploadedVideos" => required::<user::model::UserUploadedVideos>,
        "Vec<UserBatchCard>" => required::<Vec<user::model::UserBatchCard>>,
        "Vec<UserBatchInfo>" => required::<Vec<user::model::UserBatchInfo>>,
        "Vec<UserFollowTag>" => required::<Vec<user::model::UserFollowTag>>,

        "AiSummaryResponseData" => required::<video::summary::AiSummaryResponseData>,
        "GetSeasonsArchivesData" => required::<video::collection::GetSeasonsArchivesData>,
        "GetSeasonsSeriesData" => required::<video::collection::GetSeasonsSeriesData>,
        "GetSeriesArchivesData" => required::<video::collection::GetSeriesArchivesData>,
        "GetSeriesData" => required::<video::collection::GetSeriesData>,
        "InteractiveVideoInfoResponseData" => {
            required::<video::interact_video::InteractiveVideoInfoResponseData>
        }
        "OnlineTotalResponseData" => required::<video::online::OnlineTotalResponseData>,
        "PlayUrlResponseData" => required::<video::videostream_url::PlayUrlResponseData>,
        "PlayerInfoResponseData" => required::<video::player::PlayerInfoResponseData>,
        "RcmdFeedResponseData" => required::<video::recommend::RcmdFeedResponseData>,
        "Vec<RelatedVideo>" => required::<Vec<video::recommend::RelatedVideo>>,
        "Vec<VideoPage>" => required::<Vec<video::model::VideoPage>>,
        "Vec<VideoTag>" => required::<Vec<video::tags::VideoTag>>,
        "VideoDetail" => required::<video::model::VideoDetail>,
        "VideoView" => required::<video::model::VideoView>,

        "NewListRankData" => required::<video_ranking::dynamic::NewListRankData>,
        "PopularListData" => required::<video_ranking::popular::PopularListData>,
        "PopularSeriesListData" => required::<video_ranking::popular::PopularSeriesListData>,
        "PopularSeriesOneData" => required::<video_ranking::popular::PopularSeriesOneData>,
        "PreciousVideoData" => required::<video_ranking::precious_videos::PreciousVideoData>,
        "RankingListData" => required::<video_ranking::ranking::RankingListData>,
        "RegionArchivesData" => required::<video_ranking::dynamic::RegionArchivesData>,

        "VipCenterData" => required::<vip::center::VipCenterData>,

        "UserWallet" => required::<wallet::info::UserWallet>,

        "HeaderData" => required::<web_widget::header::HeaderData>,
        "OnlineData" => required::<web_widget::zone_upload::OnlineData>,
        "RegionBannerData" => required::<web_widget::banner::RegionBannerData>,
        _ => {
            return Err(BpiError::invalid_parameter(
                "rust_model",
                "契约模型尚未注册",
            ));
        }
    })
}
