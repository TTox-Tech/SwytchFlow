# Run a synthetic studio

[Guide](START.md) · [Build prerequisites](../README.md#linux-desktop) · [Local operations](DESKTOP.md)

Use an isolated OS profile with synthetic data. The desktop stores email, address and settings in plaintext. A workspace selector is not an access control boundary.

1. **Create** Northstar Studio. Choose en-IN, INR, Asia/Kolkata, 09:00 and 18:00. Before adding a brand, Overview should show Draft only. [Setup](screenshots/setup.png)
2. **Add two brands** under Brands. Give Frame & Field and Northstar Films different account aliases. Use studio@example.org and a fictional address. Select Frame & Field. [Brand management](screenshots/brands.png)
3. **Review** the displayed identity and contact fields. Name is required. Choose Phone and prepare a new review. Verify the revision and visible fields before approving. An approval records a local decision. No message or invoice leaves the device. [Layout](screenshots/layout.png)
4. **Restart** and verify the same workspace, selected brand and fields. Change business hours or switch to the second brand. The earlier approval must no longer apply. [Overview](screenshots/native.png)
5. **Preview** the editor recipe. Close it and check that the live contact count has not increased. [Recipes](screenshots/recipes.png)

## Troubleshooting

| Observation | What to check | Safe next step |
|---|---|---|
| An edit failed | Duplicate alias, invalid interval or changed revision | Copy unsaved input before Reload. Compare the new values before resubmitting. |
| A decision expired or was declined | Review state, identity and field visibility | Prepare a fresh version and review it again. |
| Totals differ between brands | Selected brand and unassigned rows | Confirm the workspace and brand. Switching scope does not move contacts. |
| CLI and desktop disagree | File paths and user profile | Open the same private file. A new path may create an empty database. |
| Storage is unavailable | Free space and directory permissions | Stop writes. Preserve the database and sidecars together after closing all clients. There is no verified restore command yet. |

For a reproducible issue report the operating system, revision, synthetic steps and observed result. Follow [security reporting](../SECURITY.md) for sensitive issues. Never attach the live database.
