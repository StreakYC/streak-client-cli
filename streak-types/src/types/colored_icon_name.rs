pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ColoredIconName {
    SmartToy,
    FamilyStar,
    HeadsetMic,
    SupportAgent,
    PersonSearch,
    DocumentSearch,
    Stethoscope,
    InsertChart,
    CodeXml,
    FrameBug,
    Build,
    Sell,
    AttachMoney,
    MoneyBag,
    DeliveryTruckSpeed,
    Package2,
    Notifications,
    Handshake,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ColoredIconName {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SmartToy => serializer.serialize_str("smart_toy"),
            Self::FamilyStar => serializer.serialize_str("family_star"),
            Self::HeadsetMic => serializer.serialize_str("headset_mic"),
            Self::SupportAgent => serializer.serialize_str("support_agent"),
            Self::PersonSearch => serializer.serialize_str("person_search"),
            Self::DocumentSearch => serializer.serialize_str("document_search"),
            Self::Stethoscope => serializer.serialize_str("stethoscope"),
            Self::InsertChart => serializer.serialize_str("insert_chart"),
            Self::CodeXml => serializer.serialize_str("code_xml"),
            Self::FrameBug => serializer.serialize_str("frame_bug"),
            Self::Build => serializer.serialize_str("build"),
            Self::Sell => serializer.serialize_str("sell"),
            Self::AttachMoney => serializer.serialize_str("attach_money"),
            Self::MoneyBag => serializer.serialize_str("money_bag"),
            Self::DeliveryTruckSpeed => serializer.serialize_str("delivery_truck_speed"),
            Self::Package2 => serializer.serialize_str("package_2"),
            Self::Notifications => serializer.serialize_str("notifications"),
            Self::Handshake => serializer.serialize_str("handshake"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ColoredIconName {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "smart_toy" => Ok(Self::SmartToy),
            "family_star" => Ok(Self::FamilyStar),
            "headset_mic" => Ok(Self::HeadsetMic),
            "support_agent" => Ok(Self::SupportAgent),
            "person_search" => Ok(Self::PersonSearch),
            "document_search" => Ok(Self::DocumentSearch),
            "stethoscope" => Ok(Self::Stethoscope),
            "insert_chart" => Ok(Self::InsertChart),
            "code_xml" => Ok(Self::CodeXml),
            "frame_bug" => Ok(Self::FrameBug),
            "build" => Ok(Self::Build),
            "sell" => Ok(Self::Sell),
            "attach_money" => Ok(Self::AttachMoney),
            "money_bag" => Ok(Self::MoneyBag),
            "delivery_truck_speed" => Ok(Self::DeliveryTruckSpeed),
            "package_2" => Ok(Self::Package2),
            "notifications" => Ok(Self::Notifications),
            "handshake" => Ok(Self::Handshake),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ColoredIconName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SmartToy => write!(f, "smart_toy"),
            Self::FamilyStar => write!(f, "family_star"),
            Self::HeadsetMic => write!(f, "headset_mic"),
            Self::SupportAgent => write!(f, "support_agent"),
            Self::PersonSearch => write!(f, "person_search"),
            Self::DocumentSearch => write!(f, "document_search"),
            Self::Stethoscope => write!(f, "stethoscope"),
            Self::InsertChart => write!(f, "insert_chart"),
            Self::CodeXml => write!(f, "code_xml"),
            Self::FrameBug => write!(f, "frame_bug"),
            Self::Build => write!(f, "build"),
            Self::Sell => write!(f, "sell"),
            Self::AttachMoney => write!(f, "attach_money"),
            Self::MoneyBag => write!(f, "money_bag"),
            Self::DeliveryTruckSpeed => write!(f, "delivery_truck_speed"),
            Self::Package2 => write!(f, "package_2"),
            Self::Notifications => write!(f, "notifications"),
            Self::Handshake => write!(f, "handshake"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
