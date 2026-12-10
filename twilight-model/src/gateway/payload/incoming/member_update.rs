use crate::user::AvatarDecorationData;
use crate::{
    guild::MemberFlags,
    id::{
        Id,
        marker::{GuildMarker, RoleMarker},
    },
    user::User,
    util::{ImageHash, Timestamp},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct MemberUpdate {
    /// Member's guild avatar.
    pub avatar: Option<ImageHash>,
    pub banner: Option<ImageHash>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_decoration_data: Option<AvatarDecorationData>,
    pub communication_disabled_until: Option<Timestamp>,
    pub guild_id: Id<GuildMarker>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MemberFlags>,
    pub deaf: Option<bool>,
    pub joined_at: Option<Timestamp>,
    pub mute: Option<bool>,
    pub nick: Option<String>,
    /// Whether the user has yet to pass the guild's [Membership Screening]
    /// requirements.
    ///
    /// Note: This field is still under refactoring by Discord. For more info,
    /// check this [issue] and [pull request].
    ///
    /// [Membership Screening]: https://support.discord.com/hc/en-us/articles/1500000466882
    /// [issue]: https://github.com/discord/discord-api-docs/issues/2567
    /// [pull request]: https://github.com/discord/discord-api-docs/pull/2547
    #[serde(default)]
    pub pending: bool,
    pub premium_since: Option<Timestamp>,
    pub roles: Vec<Id<RoleMarker>>,
    /// Time until which Discord has flagged the member for unusual DM
    /// activity.
    ///
    /// Undocumented by Discord. `None` if the field was not sent, `Some(None)`
    /// if it was sent as `null` (the flag was cleared) and `Some(Some(_))` if
    /// a timestamp was sent.
    #[allow(clippy::option_option)]
    #[serde(
        default,
        deserialize_with = "crate::util::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub unusual_dm_activity_until: Option<Option<Timestamp>>,
    pub user: User,
}

#[cfg(test)]
mod tests {
    use super::MemberUpdate;
    use crate::{
        guild::MemberFlags,
        id::Id,
        test::image_hash,
        user::{User, UserFlags},
        util::Timestamp,
    };
    use serde_test::Token;

    #[test]
    #[allow(clippy::too_many_lines)]
    fn member_update() {
        let joined_at = Some(Timestamp::from_micros(1_488_234_110_121_000).expect("non zero"));
        let communication_disabled_until =
            Timestamp::from_micros(1_641_027_600_000_000).expect("non zero");

        let value = MemberUpdate {
            avatar: None,
            banner: None,
            avatar_decoration_data: None,
            communication_disabled_until: Some(communication_disabled_until),
            guild_id: Id::new(1_234),
            flags: Some(MemberFlags::empty()),
            deaf: Some(false),
            joined_at,
            mute: Some(false),
            nick: Some("Twilight".to_string()),
            pending: false,
            premium_since: None,
            roles: vec![],
            unusual_dm_activity_until: None,
            user: User {
                accent_color: None,
                avatar_decoration: None,
                avatar_decoration_data: None,
                banner: None,
                name: "Twilight Sparkle".to_string(),
                id: Id::new(424_242),
                discriminator: 1234,
                avatar: Some(image_hash::AVATAR),
                bot: false,
                email: None,
                flags: None,
                global_name: Some("test".to_string()),
                locale: None,
                mfa_enabled: None,
                premium_type: None,
                primary_guild: None,
                public_flags: None,
                system: None,
                verified: None,
            },
        };

        serde_test::assert_tokens(
            &value,
            &[
                Token::Struct {
                    name: "MemberUpdate",
                    len: 13,
                },
                Token::Str("avatar"),
                Token::None,
                Token::Str("banner"),
                Token::None,
                Token::Str("communication_disabled_until"),
                Token::Some,
                Token::Str("2022-01-01T09:00:00.000000+00:00"),
                Token::Str("guild_id"),
                Token::NewtypeStruct { name: "Id" },
                Token::Str("1234"),
                Token::Str("flags"),
                Token::Some,
                Token::U64(0),
                Token::Str("deaf"),
                Token::Some,
                Token::Bool(false),
                Token::Str("joined_at"),
                Token::Some,
                Token::Str("2017-02-27T22:21:50.121000+00:00"),
                Token::Str("mute"),
                Token::Some,
                Token::Bool(false),
                Token::Str("nick"),
                Token::Some,
                Token::Str("Twilight"),
                Token::Str("pending"),
                Token::Bool(false),
                Token::Str("premium_since"),
                Token::None,
                Token::Str("roles"),
                Token::Seq { len: Some(0) },
                Token::SeqEnd,
                Token::Str("user"),
                Token::Struct {
                    name: "User",
                    len: 10,
                },
                Token::Str("accent_color"),
                Token::None,
                Token::Str("avatar"),
                Token::Some,
                Token::Str(image_hash::AVATAR_INPUT),
                Token::Str("avatar_decoration"),
                Token::None,
                Token::Str("avatar_decoration_data"),
                Token::None,
                Token::Str("banner"),
                Token::None,
                Token::Str("bot"),
                Token::Bool(false),
                Token::Str("discriminator"),
                Token::Str("1234"),
                Token::Str("global_name"),
                Token::Some,
                Token::Str("test"),
                Token::Str("id"),
                Token::NewtypeStruct { name: "Id" },
                Token::Str("424242"),
                Token::Str("username"),
                Token::Str("Twilight Sparkle"),
                Token::StructEnd,
                Token::StructEnd,
            ],
        )
    }

    #[test]
    fn unusual_dm_activity_until_present_null_absent() {
        let base = |extra: &str| {
            format!(
                r#"{{"guild_id":"1234","roles":[],"user":{{"id":"3","username":"twilight","discriminator":"0001","avatar":null,"public_flags":1048576}}{extra}}}"#
            )
        };

        let present = serde_json::from_str::<MemberUpdate>(&base(
            r#","unusual_dm_activity_until":"2026-12-01T10:00:00.000000+00:00""#,
        ))
        .unwrap();
        assert_eq!(
            present.unusual_dm_activity_until,
            Some(Some(
                Timestamp::parse("2026-12-01T10:00:00.000000+00:00").unwrap()
            ))
        );
        assert_eq!(
            serde_json::to_value(&present).unwrap()["unusual_dm_activity_until"],
            "2026-12-01T10:00:00.000000+00:00"
        );

        let null =
            serde_json::from_str::<MemberUpdate>(&base(r#","unusual_dm_activity_until":null"#))
                .unwrap();
        assert_eq!(null.unusual_dm_activity_until, Some(None));
        let value = serde_json::to_value(&null).unwrap();
        assert!(value["unusual_dm_activity_until"].is_null());
        assert!(
            value
                .as_object()
                .unwrap()
                .contains_key("unusual_dm_activity_until")
        );

        let absent = serde_json::from_str::<MemberUpdate>(&base("")).unwrap();
        assert_eq!(absent.unusual_dm_activity_until, None);
        assert!(
            !serde_json::to_value(&absent)
                .unwrap()
                .as_object()
                .unwrap()
                .contains_key("unusual_dm_activity_until")
        );
        assert_eq!(absent.user.public_flags, Some(UserFlags::SPAMMER));
    }
}
