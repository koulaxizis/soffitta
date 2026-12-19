# Security policy

Soffitta's tools delete files (Junk cleaner) and shut the computer down (Shutdown timer), so a security flaw matters. Thank you for reporting one privately.

## How to report

- **Preferred:** GitHub private vulnerability reporting. In this repository, open **Security › Report a vulnerability**. Only the maintainer sees the report.
- **Otherwise:** write to the contact address on [koulaxizis.gr](https://koulaxizis.gr/) with "Soffitta security" in the subject.

Please do not open a public issue or pull request for a security flaw.

Include what you can: the tool and its version (from the file name of the release), the system, the steps to reproduce, and what an attacker gains. A proof of concept helps but is not required.

## What happens next

- An answer within **7 days**, saying whether the report is confirmed.
- A fix as soon as it is ready, in a new release of that tool with a note in its release notes.
- Public disclosure after the fix, or after **90 days** at the latest, agreed with you. You are credited unless you ask not to be.

## Scope

- Every tool in `apps/` and its release files on GitHub Releases (check them against `SHA256SUMS.txt`)
- The site soffitta.site

Out of scope: copies of the tools downloaded from anywhere other than this repository's Releases, and flaws in third-party code that are already fixed upstream (please tell us if we ship an old version).

## Supported versions

Only the latest release of each tool gets security fixes.

## Personal data

The tools collect and send no personal data. If a flaw ever exposes personal data, the maintainer follows the breach plan shared by all of Christos Koulaxizis's projects: contain it at once, record it, assess the risk, notify the Hellenic Data Protection Authority within 72 hours when there is a risk (GDPR Art. 33), and tell the people affected when the risk is high (Art. 34).

## What reports may contain

Reports are used only to fix the flaw and are deleted one year after the issue is closed. Please do not send other people's personal data.
