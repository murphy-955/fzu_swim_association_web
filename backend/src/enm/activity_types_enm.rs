use serde::{Deserialize, Serialize};

/// 游泳项目名称枚举
///
/// 序列化及数据库中存储的值与旧版 Java `ActivityTypesEnum` 的枚举名保持一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
pub enum ActivityTypesEnm {
    /// 男子50米自由泳
    #[serde(rename = "MAN_FREESTYLE_50M")]
    #[sqlx(rename = "MAN_FREESTYLE_50M")]
    ManFreestyle50m,
    /// 女子50米自由泳
    #[serde(rename = "WOMAN_FREESTYLE_50M")]
    #[sqlx(rename = "WOMAN_FREESTYLE_50M")]
    WomanFreestyle50m,
    /// 男子100米自由泳
    #[serde(rename = "MAN_FREESTYLE_100M")]
    #[sqlx(rename = "MAN_FREESTYLE_100M")]
    ManFreestyle100m,
    /// 女子100米自由泳
    #[serde(rename = "WOMAN_FREESTYLE_100M")]
    #[sqlx(rename = "WOMAN_FREESTYLE_100M")]
    WomanFreestyle100m,
    /// 男子200米自由泳
    #[serde(rename = "MAN_FREESTYLE_200M")]
    #[sqlx(rename = "MAN_FREESTYLE_200M")]
    ManFreestyle200m,
    /// 女子200米自由泳
    #[serde(rename = "WOMAN_FREESTYLE_200M")]
    #[sqlx(rename = "WOMAN_FREESTYLE_200M")]
    WomanFreestyle200m,
    /// 男子400米自由泳
    #[serde(rename = "MAN_FREESTYLE_400M")]
    #[sqlx(rename = "MAN_FREESTYLE_400M")]
    ManFreestyle400m,
    /// 女子400米自由泳
    #[serde(rename = "WOMAN_FREESTYLE_400M")]
    #[sqlx(rename = "WOMAN_FREESTYLE_400M")]
    WomanFreestyle400m,
    /// 男子800米自由泳
    #[serde(rename = "MAN_FREESTYLE_800M")]
    #[sqlx(rename = "MAN_FREESTYLE_800M")]
    ManFreestyle800m,
    /// 女子800米自由泳
    #[serde(rename = "WOMAN_FREESTYLE_800M")]
    #[sqlx(rename = "WOMAN_FREESTYLE_800M")]
    WomanFreestyle800m,
    /// 男子1500米自由泳
    #[serde(rename = "MAN_FREESTYLE_1500M")]
    #[sqlx(rename = "MAN_FREESTYLE_1500M")]
    ManFreestyle1500m,
    /// 女子1500米自由泳
    #[serde(rename = "WOMAN_FREESTYLE_1500M")]
    #[sqlx(rename = "WOMAN_FREESTYLE_1500M")]
    WomanFreestyle1500m,
    /// 男子50米蛙泳
    #[serde(rename = "MAN_BREASTSTROKE_50M")]
    #[sqlx(rename = "MAN_BREASTSTROKE_50M")]
    ManBreaststroke50m,
    /// 女子50米蛙泳
    #[serde(rename = "WOMAN_BREASTSTROKE_50M")]
    #[sqlx(rename = "WOMAN_BREASTSTROKE_50M")]
    WomanBreaststroke50m,
    /// 男子100米蛙泳
    #[serde(rename = "MAN_BREASTSTROKE_100M")]
    #[sqlx(rename = "MAN_BREASTSTROKE_100M")]
    ManBreaststroke100m,
    /// 女子100米蛙泳
    #[serde(rename = "WOMAN_BREASTSTROKE_100M")]
    #[sqlx(rename = "WOMAN_BREASTSTROKE_100M")]
    WomanBreaststroke100m,
    /// 男子200米蛙泳
    #[serde(rename = "MAN_BREASTSTROKE_200M")]
    #[sqlx(rename = "MAN_BREASTSTROKE_200M")]
    ManBreaststroke200m,
    /// 女子200米蛙泳
    #[serde(rename = "WOMAN_BREASTSTROKE_200M")]
    #[sqlx(rename = "WOMAN_BREASTSTROKE_200M")]
    WomanBreaststroke200m,
    /// 男子50米蝶泳
    #[serde(rename = "MAN_BUTTERFLY_50M")]
    #[sqlx(rename = "MAN_BUTTERFLY_50M")]
    ManButterfly50m,
    /// 女子50米蝶泳
    #[serde(rename = "WOMAN_BUTTERFLY_50M")]
    #[sqlx(rename = "WOMAN_BUTTERFLY_50M")]
    WomanButterfly50m,
    /// 男子100米蝶泳
    #[serde(rename = "MAN_BUTTERFLY_100M")]
    #[sqlx(rename = "MAN_BUTTERFLY_100M")]
    ManButterfly100m,
    /// 女子100米蝶泳
    #[serde(rename = "WOMAN_BUTTERFLY_100M")]
    #[sqlx(rename = "WOMAN_BUTTERFLY_100M")]
    WomanButterfly100m,
    /// 男子200米蝶泳
    #[serde(rename = "MAN_BUTTERFLY_200M")]
    #[sqlx(rename = "MAN_BUTTERFLY_200M")]
    ManButterfly200m,
    /// 女子200米蝶泳
    #[serde(rename = "WOMAN_BUTTERFLY_200M")]
    #[sqlx(rename = "WOMAN_BUTTERFLY_200M")]
    WomanButterfly200m,
    /// 男子50米仰泳
    #[serde(rename = "MAN_BACKSTROKE_50M")]
    #[sqlx(rename = "MAN_BACKSTROKE_50M")]
    ManBackstroke50m,
    /// 女子50米仰泳
    #[serde(rename = "WOMAN_BACKSTROKE_50M")]
    #[sqlx(rename = "WOMAN_BACKSTROKE_50M")]
    WomanBackstroke50m,
    /// 男子100米仰泳
    #[serde(rename = "MAN_BACKSTROKE_100M")]
    #[sqlx(rename = "MAN_BACKSTROKE_100M")]
    ManBackstroke100m,
    /// 女子100米仰泳
    #[serde(rename = "WOMAN_BACKSTROKE_100M")]
    #[sqlx(rename = "WOMAN_BACKSTROKE_100M")]
    WomanBackstroke100m,
    /// 男子200米仰泳
    #[serde(rename = "MAN_BACKSTROKE_200M")]
    #[sqlx(rename = "MAN_BACKSTROKE_200M")]
    ManBackstroke200m,
    /// 女子200米仰泳
    #[serde(rename = "WOMAN_BACKSTROKE_200M")]
    #[sqlx(rename = "WOMAN_BACKSTROKE_200M")]
    WomanBackstroke200m,
    /// 男子200米混合泳
    #[serde(rename = "MAN_MEDLEY_200M")]
    #[sqlx(rename = "MAN_MEDLEY_200M")]
    ManMedley200m,
    /// 女子200米混合泳
    #[serde(rename = "WOMAN_MEDLEY_200M")]
    #[sqlx(rename = "WOMAN_MEDLEY_200M")]
    WomanMedley200m,
    /// 男子400米混合泳
    #[serde(rename = "MAN_MEDLEY_400M")]
    #[sqlx(rename = "MAN_MEDLEY_400M")]
    ManMedley400m,
    /// 女子400米混合泳
    #[serde(rename = "WOMAN_MEDLEY_400M")]
    #[sqlx(rename = "WOMAN_MEDLEY_400M")]
    WomanMedley400m,
    /// 男子4×100米自由泳接力
    #[serde(rename = "MENS_RELAY_FREESTYLE_50M4_100M")]
    #[sqlx(rename = "MENS_RELAY_FREESTYLE_50M4_100M")]
    MensRelayFreestyle4x100m,
    /// 女子4×100米自由泳接力
    #[serde(rename = "WOMEN_RELAY_FREESTYLE_4_100M")]
    #[sqlx(rename = "WOMEN_RELAY_FREESTYLE_4_100M")]
    WomenRelayFreestyle4x100m,
    /// 男子4×200米自由泳接力
    #[serde(rename = "MENS_RELAY_FREESTYLE_4_200M")]
    #[sqlx(rename = "MENS_RELAY_FREESTYLE_4_200M")]
    MensRelayFreestyle4x200m,
    /// 女子4×200米自由泳接力
    #[serde(rename = "WOMEN_RELAY_FREESTYLE_4_200M")]
    #[sqlx(rename = "WOMEN_RELAY_FREESTYLE_4_200M")]
    WomenRelayFreestyle4x200m,
    /// 男子4×100米混合泳接力
    #[serde(rename = "MANS_RELAY_MEDLEY_4_100M")]
    #[sqlx(rename = "MANS_RELAY_MEDLEY_4_100M")]
    MensRelayMedley4x100m,
    /// 女子4×100米混合泳接力
    #[serde(rename = "WOMEN_RELAY_MEDLEY_4_100M")]
    #[sqlx(rename = "WOMEN_RELAY_MEDLEY_4_100M")]
    WomenRelayMedley4x100m,
    /// 男女4×100米混合泳接力
    #[serde(rename = "MAN_AND_WOMEN_RELAY_MEDLEY_4_100M")]
    #[sqlx(rename = "MAN_AND_WOMEN_RELAY_MEDLEY_4_100M")]
    ManAndWomenRelayMedley4x100m,
    //----------------------------------------------------------------------------------------------
    // 以下是为适应福州大学振奋杯而新增的非奥运项目
    /// 男子4×50米自由泳接力
    #[serde(rename = "MANS_FREESTYLE_FREESTYLE_50_100M")]
    #[sqlx(rename = "MANS_FREESTYLE_FREESTYLE_50_100M")]
    MensRelayFreestyle4x50m,
    /// 女子4×50米自由泳接力
    #[serde(rename = "WOMEN_FREESTYLE_50_100M")]
    #[sqlx(rename = "WOMEN_FREESTYLE_50_100M")]
    WomenRelayFreestyle4x50m,
    /// 男女4×50米自由泳接力
    #[serde(rename = "MANS_AND_WOMEN_FREESTYLE_50_100M")]
    #[sqlx(rename = "MANS_AND_WOMEN_FREESTYLE_50_100M")]
    ManAndWomenRelayFreestyle4x50m,
    /// 男子4×50米混合泳接力
    #[serde(rename = "MANS_RELAY_MEDLEY_4_50M")]
    #[sqlx(rename = "MANS_RELAY_MEDLEY_4_50M")]
    MensRelayMedley4x50m,
    /// 女子4×50米混合泳接力
    #[serde(rename = "WOMEN_RELAY_MEDLEY_4_50M")]
    #[sqlx(rename = "WOMEN_RELAY_MEDLEY_4_50M")]
    WomenRelayMedley4x50m,
    /// 男女4×50米混合泳接力
    #[serde(rename = "MAN_AND_WOMAN_RELAY_MEDLEY_4_50M")]
    #[sqlx(rename = "MAN_AND_WOMAN_RELAY_MEDLEY_4_50M")]
    ManAndWomenRelayMedley4x50m,
}

impl ActivityTypesEnm {
    /// 获取项目的中文名称，如 `男子50米自由泳`
    pub const fn activity_name(self) -> &'static str {
        match self {
            Self::ManFreestyle50m => "男子50米自由泳",
            Self::WomanFreestyle50m => "女子50米自由泳",
            Self::ManFreestyle100m => "男子100米自由泳",
            Self::WomanFreestyle100m => "女子100米自由泳",
            Self::ManFreestyle200m => "男子200米自由泳",
            Self::WomanFreestyle200m => "女子200米自由泳",
            Self::ManFreestyle400m => "男子400米自由泳",
            Self::WomanFreestyle400m => "女子400米自由泳",
            Self::ManFreestyle800m => "男子800米自由泳",
            Self::WomanFreestyle800m => "女子800米自由泳",
            Self::ManFreestyle1500m => "男子1500米自由泳",
            Self::WomanFreestyle1500m => "女子1500米自由泳",
            Self::ManBreaststroke50m => "男子50米蛙泳",
            Self::WomanBreaststroke50m => "女子50米蛙泳",
            Self::ManBreaststroke100m => "男子100米蛙泳",
            Self::WomanBreaststroke100m => "女子100米蛙泳",
            Self::ManBreaststroke200m => "男子200米蛙泳",
            Self::WomanBreaststroke200m => "女子200米蛙泳",
            Self::ManButterfly50m => "男子50米蝶泳",
            Self::WomanButterfly50m => "女子50米蝶泳",
            Self::ManButterfly100m => "男子100米蝶泳",
            Self::WomanButterfly100m => "女子100米蝶泳",
            Self::ManButterfly200m => "男子200米蝶泳",
            Self::WomanButterfly200m => "女子200米蝶泳",
            Self::ManBackstroke50m => "男子50米仰泳",
            Self::WomanBackstroke50m => "女子50米仰泳",
            Self::ManBackstroke100m => "男子100米仰泳",
            Self::WomanBackstroke100m => "女子100米仰泳",
            Self::ManBackstroke200m => "男子200米仰泳",
            Self::WomanBackstroke200m => "女子200米仰泳",
            Self::ManMedley200m => "男子200米混合泳",
            Self::WomanMedley200m => "女子200米混合泳",
            Self::ManMedley400m => "男子400米混合泳",
            Self::WomanMedley400m => "女子400米混合泳",
            Self::MensRelayFreestyle4x100m => "男子4×100米自由泳接力",
            Self::WomenRelayFreestyle4x100m => "女子4×100米自由泳接力",
            Self::MensRelayFreestyle4x200m => "男子4×200米自由泳接力",
            Self::WomenRelayFreestyle4x200m => "女子4×200米自由泳接力",
            Self::MensRelayMedley4x100m => "男子4×100米混合泳接力",
            Self::WomenRelayMedley4x100m => "女子4×100米混合泳接力",
            Self::ManAndWomenRelayMedley4x100m => "男女4×100米混合泳接力",
            Self::MensRelayFreestyle4x50m => "男子4×50米自由泳接力",
            Self::WomenRelayFreestyle4x50m => "女子4×50米自由泳接力",
            Self::ManAndWomenRelayFreestyle4x50m => "男女4×50米自由泳接力",
            Self::MensRelayMedley4x50m => "男子4×50米混合泳接力",
            Self::WomenRelayMedley4x50m => "女子4×50米混合泳接力",
            Self::ManAndWomenRelayMedley4x50m => "男女4×50米混合泳接力",
        }
    }
}
