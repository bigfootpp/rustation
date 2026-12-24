## List partys
**URL:** `POST https://m.np.playstation.com/api/sessionManager/v2/sys/gameBase/parties/bulkGet`

**Body:**
```json
{"groupInvitedPartySessions": []}
```

**Headers:**
```json
{
  "user-agent": "okhttp/4.12.0",
  "x-psn-request-id": <uuid4>,
  "x-psn-sampled": "0",
  "x-psn-span-id": <random_16_hex_chars>,
  "x-psn-trace-id": <random_16_hex_chars>,
  "x-psn-app-ver": "PlayStationApp-Android/26.11.2",
  "authorization": "Bearer <access_token>",
  "accept-language": "en-US",
  "content-type": "application/json",
}
```

**Response:**
**Body:**
```json
{
  "parties": []
}
```
