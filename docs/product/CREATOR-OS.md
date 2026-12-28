# Creator OS: one campaign, every platform

Make a piece of content once. SwytchFlow prepares a proper version for each platform, a person
approves, and each one posts by itself at its time. Researched on 28 December 2026. Nothing here is
built yet.

**Chhote mein:** Ek campaign banao, jaise naya explainer video. App usse Instagram ke liye khada
video, YouTube ke liye poora video, LinkedIn ke liye professional post aur X ke liye chhoti post
bana kar dikhata hai. Aap dekh kar haan karte ho. Phir har post apne time par jaati hai. Ek platform
fail ho to baaki par asar nahi, aur koi post do baar nahi jaati.

## 1. Can you connect your own account?

Yes. Accounts are connected through each platform's official sign-in.

| Platform | Own account | Customers' accounts, later |
|---|---|---|
| Instagram | Must be a Business or Creator account. Needs your own Meta developer app. [No app review](https://developers.facebook.com/documentation/instagram-platform/app-review) if it serves only accounts you own or manage | [App review and business verification](https://developers.facebook.com/documentation/instagram-platform/overview) |
| Facebook Page | You must manage the Page. A personal profile is not covered | Not checked. Expect the same Meta review |
| Threads | Its own permissions, `threads_basic` and `threads_content_publish` | Not checked. Expect the same Meta review |
| YouTube | Google project with the YouTube API switched on | Google's own sign-in checks, not read yet. A quota audit only above 100 uploads a day |
| LinkedIn profile | [Open to all developers](https://learn.microsoft.com/en-us/linkedin/shared/authentication/getting-access) with "Share on LinkedIn" | Same permission |
| LinkedIn company page | LinkedIn must approve the app for its Community Management API | Same, then a demo to LinkedIn for the full tier |
| X | Developer account with prepaid credit | Same, and we carry the cost or pass it on |

**Meta One is not the connection.** [Meta One](https://about.fb.com/news/2026/09/introducing-meta-one-subscription-service/)
is Meta's paid subscription for badges and extra features. Its launch page says nothing about
connecting other apps. An account with or without it connects the same way.

**A design limit:** a secret inside a desktop app can be copied out. For your own account, your own
app keys stay in your system keyring. For customers, sign-in goes through our server (Sprint 17) or
Swytchcode, never a secret shipped in the installer.

## 2. Platform rules the app must know

These live in one rules file per platform, with the source and the date checked.

| | Text | Video | Pictures | Limit |
|---|---|---|---|---|
| [Instagram](https://developers.facebook.com/documentation/instagram-platform/instagram-graph-api/reference/ig-user/media) | 2,200 characters, 30 hashtags | Reel 3 s to 15 min, 300 MB, 9:16 best. Story 3 to 60 s, 100 MB | JPEG only, 8 MB, 4:5 to 1.91:1 | [100 posts](https://developers.facebook.com/documentation/instagram-platform/content-publishing) in 24 h |
| [Threads](https://developers.facebook.com/documentation/threads/overview) | 500 characters | Up to 5 min, 1 GB | JPEG or PNG, 8 MB | 250 posts in 24 h |
| YouTube | [Title 100, description 5,000, tags 500 in total](https://developers.google.com/youtube/v3/docs/videos?hl=en) | [256 GB](https://developers.google.com/youtube/data/reference/rest/v3/videos/insert). [Short: up to 3 min, square or vertical](https://support.google.com/youtube/answer/15424877?hl=en) | Thumbnail | [100 uploads a day](https://developers.google.com/youtube/data/determine_quota_cost) for the whole project |
| LinkedIn | Limit not stated in the page read | [MP4, 3 s to 30 min, 500 MB](https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/videos-api?view=li-lms-2026-11) | Several pictures, or a [PDF up to 100 MB and 300 pages](https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/documents-api?view=li-lms-2025-11) | Company page tier starts at [100 calls per member a day](https://learn.microsoft.com/en-us/linkedin/marketing/increasing-access?view=li-lms-2026-06) |
| X | To confirm with a test account | [Up to 20 min on a normal account](https://docs.x.com/changelog) | [5 MB](https://docs.x.com/x-api/media/quickstart/best-practices) | [100 posts in 15 min](https://docs.x.com/x-api/fundamentals/rate-limits) |

Where a platform's own pages disagree, the app uses the smaller number until a test shows otherwise:

- Instagram carousel: 10 items on one page, 20 on another.
- Instagram posts a day: 100 in one place, 50 in another.
- LinkedIn video: 500 MB in the specifications, 5 GB in a field description.
- X video size: 512 MB on one page, 8 GB in the September 2026 changelog.

### Rules that change the design

- **Do not post the same thing everywhere.** X bans [duplicate or nearly the same posts](https://help.x.com/en/rules-and-policies/x-automation)
  on one account or across your accounts. So every version is really different.
- **Instagram needs a public link to the file**, or an upload that works only through Facebook
  Login. YouTube takes the file straight from the computer. So Instagram uses the Facebook route in
  the desktop app.
- **A Short over one minute with a copyright claim is [blocked everywhere](https://support.google.com/youtube/answer/15424877?hl=en).**
  The app asks about music before posting.
- **YouTube uploads can go public.** New projects were held to private videos until
  [2 November 2026](https://developers.google.com/youtube/data/revision_history). That limit is gone.
- **YouTube wants the uploader to confirm** that the video follows its Community Guidelines. This is
  one tick on the approval screen.
- **YouTube numbers are not mixed** with other platforms' numbers into one score. They are shown
  side by side.
- **AI-made content is declared.** Instagram and YouTube have a field for it. India's rules since
  [20 February 2026](https://www.hlc.com/en/publications/india-introduces-mandatory-labelling-for-ai-and-3hour-takedown-for-illegal-content)
  make large platforms ask for this. Colour correction and similar edits are not covered.

## 3. How it works

```text
Campaign  "New explainer, week 1"
  |
Master    the original video, the message, the link, the goal
  |
Versions  one per platform and format, each with its own text, crop, length and cover
  |
Check     length, size, format, music, AI label, link, duplicate text
  |
Approve   a person sees the exact post for each platform
  |
Place     one placement per platform, each with its own time and state
  |
Results   link to the live post, views, comments, leads
```

**The person decides what goes where.** Rules are set once per campaign or saved as a recipe:

| Recipe: explainer | Format | Text | Time |
|---|---|---|---|
| YouTube | Full video, 16:9 | Title, chapters, description with link | Tuesday 18:00 |
| YouTube Short | Best 45 s, 9:16, captions on screen | One line | Wednesday 12:00 |
| Instagram Reel | Best 45 s, 9:16, captions on screen, cover | Friendly, 5 hashtags | Wednesday 19:00 |
| LinkedIn | 90 s, square, or PDF slides | Professional, one lesson, question at the end | Tuesday 10:00 |
| X | 30 s clip | One strong line, no link | Tuesday 11:00 |

Times here are examples. The app suggests times only once it has the person's own results.

**Editing.** The original is never changed. Each version stores its choices (start, end, crop,
captions, cover, text), and the file is made from those. Changing the caption does not render the
video again.

- Trim, crop with a movable focus point, blurred sides when a wide video must be tall.
- Captions made from a transcript that the person can correct, in English or Hindi.
- Cover picture, brand colours, start and end cards.
- The assistant suggests clips and writes each platform's text in the person's own voice. It does
  not approve or post.

**Approval** covers the exact file, text, account and time. Any change asks again. One approval
screen can cover all platforms, with each one switched on or off.

## 4. Technical design

Module `creator`, following [ARCHITECTURE.md](ARCHITECTURE.md). It reaches platforms only through
the outbox and connectors.

| Table | Holds | Key index |
|---|---|---|
| `campaign` | Name, goal, recipe | By date |
| `content` | Master text, link, rights and AI answers | By campaign |
| `asset` | File hash, size, length, shape | Unique on hash, so one file is stored once |
| `version` | Platform, format, edit choices, text, output hash | `(content, platform)` |
| `placement` | Account, time, state, platform post id | `(state, run_at)`, and unique `(version, account, slot)` |
| `result` | Numbers per day | `(placement, day)` |

| Question | Answer |
|---|---|
| Rendering again and again? | Output is named by the hash of the original plus the edit choices. Same choices, same file, no work |
| Many posts at once? | One queue per account, so one slow platform does not hold the others. Renders run one at a time by default |
| Limits | A counter per account in the database. A post that would pass the limit moves and says so |
| N+1 on the calendar | One query for the month's placements with versions and accounts. Small previews only |
| N+1 on results | Asked in batches where the platform allows, once a day, and less often for old posts |
| Internet drops during upload | Upload continues from the last part where the platform supports it |
| Crash after posting | The state becomes "not sure". The app looks for the post before trying again |
| One platform fails | Only that placement stops. The rest go on |

**Each platform is one plugin folder** with its rules file, text counter, version maker, `prepare`,
`publish`, `confirm` and `results`. Adding TikTok later touches no other folder.

**Video tool.** FFmpeg does the work on the computer. [Its licence](https://www.ffmpeg.org/legal.html)
needs a build without GPL parts, so no libx264, plus source and credit. Which H.264 encoder to ship,
and patent fees, need a decision with a lawyer. The approach was tried in a container: a 20-second
1080p clip became vertical with blurred sides in 7 seconds, and square in 4. That test used libx264.

**Posting while the computer is off**

| Platform | Without our server |
|---|---|
| YouTube | Yes. Upload early as private with a [publish time](https://developers.google.com/youtube/v3/docs/videos?hl=en) |
| Facebook Page | Yes, for Page posts [10 minutes to 30 days](https://developers.facebook.com/documentation/pages-api/posts) ahead |
| Instagram, LinkedIn, X | No timer found in their posting APIs. The computer must be on until Sprint 17 adds the server |

If the computer was off at the time, the app asks before posting late.

**Swytchcode.** Its catalogue lists Instagram, Threads, YouTube, LinkedIn and X. Whether each can
post, and upload a file, is not proven. Each is tested first. Where it cannot, we use our own
connector behind the same interface. Only the post, its file and its account go out. Contacts, deals
and notes do not.

## 5. What it costs to run

| Item | Cost |
|---|---|
| X post without a link | [$0.015](https://docs.x.com/x-api/getting-started/pricing) |
| X post with a link | $0.20 |
| 30 X posts a month | $0.45 without links, $6.00 with links |
| Instagram, YouTube, LinkedIn | No price per post seen in the pages read |

The app shows the X cost before approval and has a monthly limit.

## 6. Link with the CRM

This is what a posting tool alone cannot do.

- Each placement has its own tracked link, so a lead shows which post brought it.
- A question in a comment can become a contact and a task. A person decides.
- A won deal can suggest a customer story. It needs that customer's permission on record.

## 7. Order of work

| Sprint | Result |
|---|---|
| 31 | Campaign, versions, rules and previews. Copy and download by hand works |
| 32 | Video and picture formats made on the computer |
| 33 | YouTube and Instagram post for real, from a test account first |
| 34 | LinkedIn, X, Facebook Page and Threads |
| 35 | Calendar, recipes, results and leads |

It can start once the beta (Sprint 9) is done. Sprint 31 and 32 need no platform account.

**Not in the first version:** TikTok. Posts stay private until it audits the app, and its rules
[refuse tools made only for your own accounts](https://developers.tiktok.com/docs/en/content-sharing-guidelines),
so it waits until SwytchFlow has customers. Paid ads, automatic replies and Instagram story stickers
also wait.

## 8. What the owner needs to do

1. Change the Instagram account to Business or Creator, if it is not already, and link it to a
   Facebook Page.
2. Create a Meta developer app, a Google project and a LinkedIn app. Steps will be given at Sprint 33.
3. Decide whether to put prepaid credit on X. $5 covers about 330 posts without links.
4. Give one test account or channel, so that first posts are not seen by customers.

Passwords and keys are entered in the app, never in chat.

## 9. How sure we are

Platform pages were read as extracts, and some were stored copies up to two months old. Every limit
is checked again when its connector is built. No post has been made to any platform.
