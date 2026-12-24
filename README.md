# Ohm R Vignesh: portfolio

A services portfolio with four offers: company profiles, web audits, web development and hosting.

## Who it is for

Business owners who may never have hired a web developer. It works if a visitor can say what Ohm offers after one screen, open a sample of the work, and send a useful first email.

## Files

| File | What it is |
|---|---|
| `index.html` | The portfolio. Its one script writes the enquiry email. |
| `audit.html` | A real audit of the previous version of this site, with before and after numbers. |
| `company-profile.html` | A sample company profile for a made-up company. Prints to one A4 page. |
| `2026.html` | A joke audit of my own year. Every fact in it is real. |
| `privacy.html` | Privacy policy, written from what the site really does. |
| `terms.html` | Terms for the website and for client work. |
| `404.html` | Shown by GitHub Pages for any wrong address. |
| `style.css` | Styles for every page except the company profile. |
| `img/`, `fonts/` | Pictures, and Archivo (SIL Open Font License, see `fonts/OFL.txt`). |

There is no build step. To see it locally, run `python3 -m http.server` in this folder and open http://localhost:8000.

## Design decisions

| Decision | Principle |
|---|---|
| Name on the left, menu on the right, contact at the end | Jakob's law: it works like the sites people already know |
| Four services, one main button on the first screen | Hick's law and Miller's law: few choices, easy to hold in mind |
| Every button and link row is at least 44 px tall | Fitts's law |
| Red is kept for audit marks, highlights and hover | Von Restorff effect: the marked problem is what you notice |
| The form writes the email and asks what a quote needs | Tesler's law: the page takes on the hard part |
| Every field is optional and accepts any text | Postel's law |
| No 3D and no animation library, so the page responds at once | Doherty threshold |
| The page ends on a finished message, ready to send | Peak-end rule |
| The 2026 page is linked once, from About, and not from the menu | Hick's law: a joke should not compete with the four services |
| It ends on a button to ask for an audit | Peak-end rule |
| Privacy and terms links sit in the footer | Jakob's law: that is where people look for them |
| Legal pages open with a short summary, then split into three named groups | Miller's law |
| A wrong address is circled in red pen, with one main way out | Von Restorff effect and Hick's law |
| If no email app opens, the form says what to do next | Peak-end rule: the last step does not end in silence |

## AI assistance

The site, its samples and the listed projects were made with AI assistance. The 3D work (Three.js) is labelled that way on the page and is not offered as a service.

## Before changing how the site works

`privacy.html` says there are no cookies, no tracking and no form that sends data. If you add analytics, a chat box, embedded videos or a form service, change the policy in the same commit.

The main duties of India's Digital Personal Data Protection Act, 2023 start on 13 May 2027. Read the policy again before then. It needs a way to complain to the Data Protection Board from that date.

## Before changing a number

The figures in `audit.html` and in the samples section of `index.html` come from Lighthouse 13.9.1 on its phone profile, median of three runs. If you change the page a lot, measure it again and update both.
