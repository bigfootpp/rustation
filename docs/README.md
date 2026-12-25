# PSN Party API (Unofficial)

Unofficial documentation of the PlayStation App APIs.

> Obtained through reverse engineering of the official Android PlayStation App.

**Common Headers:**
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

## Contents

- [Authentication](/docs/AUTH.md)
