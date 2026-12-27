<h1 align="center">Little Snitch 6 Family - Host-Based Firewall and DNS Filtering for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-166534?style=flat&labelColor=555" alt="Version v1.0"></p>
​
<p align="center"><i>Little Snitch 6 Family - host-based firewall, per-app outbound rules, connection timeline, DNS filtering</i></p>

<p align="center"><img src="./assets/cover.png" alt="Little Snitch 6 Family on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Grab the Installer</h2>

<p align="center">
  <a href="https://linhyildiz.github.io/little-snitch-6-family/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A network administrator who runs a small studio's mixed Mac and Windows fleet. They have used Little Snitch 6 Family for about four years, mostly to keep outbound traffic from unknown apps under control and to confirm nothing on the network is calling home.

## Opening question
​
> Q: What does Little Snitch 6 Family look like in your day to day?

It is mostly the little popup. An app tries to phone somewhere and I get a rule prompt, then I decide allow or deny and whether it is once or forever. When a machine feels slow I open the Connection Timeline and look at what actually went out.

## On the workflow

> Q: How do you start a fresh machine or a new profile?

I import the profile I already trust and let the Network Monitor sit open for the first hour. Every unknown process gets a temporary block until I recognise it. The Profiles menu makes that clean: work profile, home profile, and a strict one for the machines that handle client data.

> Q: What are you watching mid-session?

The realtime connection list, sorted by process. If some helper is reaching out to a region I do not expect, I hit the rule and tighten it in place. DNS filtering handles the rest. The moment a name resolves to something odd, I drop it before the connection even establishes.

> Q: How do you wrap up and hand things off?
​
I export the rule set per profile and archive it with the machine notes for the quarter. Anything I allowed "once" gets reviewed and either promoted to a permanent rule or deleted. That export is what I hand to the next admin, and it has saved a bad hire more than once.

## Hot takes

| Topic | Hot take |
|---|---|
| Allow once | best kept at defaults |
| Silent mode | overrated in 2024 |
| Timeline | worth learning early |
| Profiles | the real unsung hero |
| Rule reset | do it quarterly |

## Closing question

> Q: What would you tell someone starting with Little Snitch 6 Family today?

Turn on the "deny by default" posture from the first boot, not after the first incident. Adopt a habit of reviewing the once-only rules weekly. That single setting and that review loop quietly do most of the work, and everything else is just polish on top of them.

## Notes
​
Little Snitch is a trademark of Objective Development Software GmbH. This is an independent page and is not affiliated with or endorsed by the vendor. Features and behaviour can differ between releases, so check the vendor's documentation for the version you have.

<!-- m:e85c11a816 -->
