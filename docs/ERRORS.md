# Error codes

The app adds one of these codes and its fix to an error message.

| Code | What happened | What to do |
|---|---|---|
| E-101 | Swytchcode CLI missing | Reinstall SwytchFlow (it bundles swy), or set SWYTCHFLOW_SWY to the swy binary. |
| E-102 | App connection not set up | Set up the sign-in for this app in Swytchcode, then connect it again. |
| E-103 | Swytchcode plan limit reached | Wait for the limit to reset or upgrade the Swytchcode plan, then try again. |
| E-104 | Not signed in | Sign in again in Settings, under Swytchcode. |
| E-105 | Blocked by a policy | A rule in the policy pack refused this call. Nothing was sent. |
| E-107 | Access refused by the app | The connected account may not do this. Check its permissions, or connect it again. |
| E-108 | Too many requests | The connected app is slowing requests. Wait a minute, then try again. |
| E-111 | Took too long | Check the network, then try again. |
| E-112 | Saved API key refused | Forget the key in Settings, under Swytchcode, to use your browser sign-in, or replace it with a working key. |
| E-113 | No workspace chosen | Choose your workspace in Settings, under Swytchcode. |
| E-114 | Swytchcode out of reach | Check the internet connection of this computer, then try again. |
| E-115 | Connection not started | Swytchcode's own answer is in the app log: Settings, This computer. |
| E-201 | CRM data can't be opened | The key in this computer's keychain does not fit the data. Restore the keychain or a backup. Don't delete the data folder. |
| E-208 | Busy with another task | Another change is running in the app. Wait for it, then try again. |
| E-209 | Policy pack changed | In Settings, under Swytchcode, use this version's pack. The old one is backed up. |
| E-210 | Audit log can't be written | Sending is paused to keep the record whole. Check free disk space and the data folder's permissions. |
| E-301 | Draft changed | Open it under Approvals and read it again before you approve. |
| E-302 | App not connected | The draft stays where it is. Connect the app first, then approve it. |
| E-401 | Agent not set up | In Settings, under Assistant, open Setup: sign in or add its key, then Start. |
| E-402 | Agent didn't answer | The model was slow or hit its usage limit. Try again later, or add a Gemini key in Settings, under Assistant. |
