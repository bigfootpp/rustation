use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushNotification {
    pub version: String,
    pub method: u32,
    pub from: Option<SimpleUser>,
    pub to: PushRecipient,
    pub contexts: Option<Vec<PushContext>>,
    #[serde(flatten)]
    pub event: PushEvent,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimpleUser {
    pub account_id: u64,
    pub online_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushRecipient {
    pub account_id: u64,
    pub online_id: String,
    pub platform: Vec<String>,
    pub is_system_only: bool,
    pub to_system: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushContext {
    pub context_id: String,
    pub sequence_number: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "dataType", content = "body")]
pub enum PushEvent {
    #[serde(rename = "psn:sessionManager:sys:v2:ps:invitations:created")]
    InvitationCreated(DataWrapper<SessionBaseData>),

    #[serde(rename = "psn:sessionManager:sys:v2:partySession:created")]
    PartySessionCreated(DataWrapper<SessionBaseData>),

    #[serde(rename = "psn:sessionManager:sys:v2:partySession:deleted")]
    PartySessionDeleted(DataWrapper<SessionDeletedData>),

    #[serde(rename = "psn:sessionManager:sys:outside:v2:partySession:deleted")]
    PartySessionDeletedOutside(DataWrapper<SessionDeletedData>),

    #[serde(
        rename = "psn:sessionManager:sys:v2:ps:members:created",
        alias = "psn:sessionManager:sys:outside:v2:ps:members:created"
    )]
    MembersCreated(DataWrapper<MembersEventData<MemberCreated>>),

    // #[serde(rename = "psn:sessionManager:sys:outside:v2:ps:members:created")]
    // MembersCreatedOutside(DataWrapper<MembersEventData<MemberCreated>>),
    #[serde(rename = "psn:sessionManager:sys:v2:ps:m:customData3:updated")]
    MemberCustomData3Updated(DataWrapper<MembersEventData<MemberCustomData3>>),

    #[serde(rename = "psn:sessionManager:sys:v2:ps:m:customData4:updated")]
    MemberCustomData4Updated(DataWrapper<MembersEventData<MemberCustomData4>>),

    #[serde(
        rename = "psn:sessionManager:sys:v2:ps:members:deleted",
        alias = "psn:sessionManager:sys:outside:v2:ps:members:deleted"
    )]
    MembersDeleted(DataWrapper<MembersEventData<MemberDeleted>>),

    // #[serde(rename = "psn:sessionManager:sys:outside:v2:ps:members:deleted")]
    // MembersDeletedOutside(DataWrapper<MembersEventData<MemberDeleted>>),
    #[serde(rename = "psn:sessionManager:sys:v2:ps:customMessage:noSeq:created")]
    CustomMessageCreated(DataWrapper<CustomMessageData>),

    #[serde(rename = "psn:sessionManager:sys:v2:ps:owner:updated")]
    OwnerUpdated(DataWrapper<OwnerUpdatedData>),

    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DataWrapper<T> {
    pub data: T,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MembersEventData<M> {
    pub custom_properties: EventCustomProperties,
    pub members: Vec<M>,
    pub session_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventCustomProperties {
    pub from: MemberBase,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionBaseData {
    pub custom_properties: EventCustomProperties,
    pub session_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionDeletedData {
    pub custom_properties: SessionDeletedProperties,
    pub session_id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SessionDeletedProperties {
    // typo from sony (t missing in Event)
    #[serde(rename = "deletedEvenCause")]
    pub deleted_event_cause: String,
    pub from: MemberBase,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerUpdatedData {
    pub custom_properties: EventCustomProperties,
    pub owner: MemberBase,
    pub session_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomMessageData {
    pub custom_message: CustomMessage,
    pub custom_properties: EventCustomProperties,
    pub session_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomMessage {
    pub channel: String,
    pub payload: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberBase {
    pub account_id: String,
    pub device_unique_id: String,
    pub join_order: u32,
    pub online_id: String,
    pub platform: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberCreated {
    #[serde(flatten)]
    pub base: MemberBase,
    pub custom_data4: String,
    pub is_on_share_screen: bool,
    pub join_timestamp: u64,
    pub voice_chat_activated: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberCustomData3 {
    #[serde(flatten)]
    pub base: MemberBase,
    pub custom_data3: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberCustomData4 {
    #[serde(flatten)]
    pub base: MemberBase,
    pub custom_data4: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberDeleted {
    #[serde(flatten)]
    pub base: MemberBase,
    pub custom_properties: MemberDeletedProperties,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberDeletedProperties {
    pub left_event_cause: String,
}
