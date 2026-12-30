# Spectral Graph Partitioning & Cheeger Cut Engine (`spectral-cheeger-kit-lite-rust`)

**ROI & Savings:** Cuts cross-shard network chatter with mathematical min-cuts

> **OPAL Section 21 Notice:** "This project is distributed under the OPAL — Open Patent-Aware Licence. A copy of the Licence is included with this distribution."

## Engineering Overview
- **Permanent Portfolio ID:** `009-spectral-graph-partitioning-and-cheeger` (#009)
- **Edition & Stack:** LITE · Rust
- **Codebase Scale:** 46 modular code/test/benchmark files · 771 lines of pure domain logic & verification suites
- **Problem Addressed:** Naive hash-based graph sharding splits tightly coupled clusters across network hops and explodes tail latency.

## Layered Architecture Pipeline
1. **Stage 1 — Graph input**
2. **Stage 2 — sparse Laplacian**
3. **Stage 3 — eigensolver adapter**
4. **Stage 4 — partition/cut scorer**

## Verification & Test Strategy
- Known partitions; eigen residuals; cut quality and scaling benchmarks

## Build, Run & Verify
```bash
cargo run
cargo test
```

## Optional Commercial Edition
See `COMMERCIAL_PRICING.md` for optional Pro production bundles, multi-repo portfolio pricing, and suitable users.

---

## Start Free with OPAL Free ($0) → Upgrade to OPAL Premium

Every repository in this ecosystem uses **OPAL (Open Patent-Aware Licence)** with a clear **5-tier** model (**Free Users: 25 Years · Paid / Premium Users: 30–100 Years**): **use the public core free with zero royalties**, and upgrade to **OPAL Premium** when your team wants longer commercial certainty (30–100 years), the hardened production suite, private repo access, or formal commercial clearance.

| Tier | Price | Term Duration | Store / Delivery | What You Get |
| --- | --- | --- | --- | --- |
| **OPAL Free (Public Lite)** | **$0 (Free)** | **25 Years** | Public GitHub + full OPAL `LICENSE` | Royalty-free copyright & contributor-scoped patent permissions, CLI runner & unit tests |
| **OPAL Premium Developer** | **$9.99 one-time** | **30 Years** | [Polar.sh](https://polar.sh/spectral-cheeger-kit) · [Gumroad](https://gumroad.com/l/spectral-cheeger-kit) | Commercial solo/indie certificate + private Pro GitHub repo invite (Polar) or ZIP (Gumroad) |
| **OPAL Premium Business** | **$29.99 one-time** | **50 Years** | Polar.sh / Gumroad (instant) | Team-wide internal deployment rights, procurement-ready documentation & commercial clearance |
| **OPAL Premium Portfolio** | **$49.99 one-time** | **75 Years** | Polar.sh / Gumroad (instant) | Commercial certificate across the portfolio Pro editions & standard industry bundles |
| **OPAL Premium Enterprise & Royalty** | **Custom / Negotiated** | **30–100 Years** | Direct email: `0511kmp@gmail.com` | Org-wide rights, custom sublicensing/OEM terms, SBOM/security packet & written SLA |

- **Individual Pro Repo Checkout:** Start with any single Pro suite from **$4.99 one-time** (**30-year term**) at [Polar.sh](https://polar.sh/spectral-cheeger-kit) or [Gumroad](https://gumroad.com/l/spectral-cheeger-kit).
- **Why OPAL Free stays free:** Public permissions under OPAL cannot be retroactively paywalled during their granted term (see OPAL Sections 6.4, 6.8 & 14.2 below).
- **Legal Duration Note:** Multi-decade durations (25-year Free / 30–100-year Paid) operate up to maximum statutory IP limits in each jurisdiction and require IP counsel review for binding Enterprise contracts.
- **Storefront Note:** Instant checkouts hold funds safely inside **Polar.sh** and **Gumroad** with automated delivery. For invoices, multi-seat licensing, or `009-spectral-graph-partitioning-and-cheeger` enterprise evaluations, email **0511kmp@gmail.com**.

See [`COMMERCIAL_PRICING.md`](./COMMERCIAL_PRICING.md) for bundle options and [`LICENSE`](./LICENSE) for the standalone full verbatim OPAL licence text & term schedule.

---

# OPAL — Open Patent-Aware Licence

**A public software licence providing broad copyright permissions, express contributor-scoped patent rights, and an optional commercial licensing framework.**

## Preamble

OPAL — Open Patent-Aware Licence ("OPAL" or "this Licence") establishes the terms under which software, source code, documentation and other materials identified as being distributed under this Licence may be used, reproduced, modified and distributed.

OPAL is designed around four principles:

1. **Public freedom:** Individuals and organizations may use, modify, reproduce and commercially distribute the Work without paying royalties under this public Licence.
2. **Patent clarity:** Contributors expressly grant patent permissions to the extent of the patent rights they legally control.
3. **Ownership protection:** Contributors retain ownership of their intellectual property unless they separately agree otherwise in writing.
4. **Optional commercial licensing:** Authorized rights holders may offer separate commercial licences, royalties, support and enterprise services without withdrawing public rights already granted.

This Licence does not create intellectual property ownership, patent rights or licensing authority that a party does not legally possess.

---

# PART I — DEFINITIONS AND SCOPE

## 1. Definitions

For purposes of this Licence:

**1.1. "Licensor"** means the copyright owner or another person or legal entity authorized to grant the permissions in this Licence for the relevant material.

**1.2. "Work"** means the software, source code, object code, documentation, configuration files and other material that the Licensor identifies as being distributed under this Licence.

**1.3. "Contribution"** means an original work of authorship or other material intentionally submitted to the project for possible inclusion in the Work by its copyright owner or an authorized representative.

**1.4. "Contributor"** means an individual or legal entity whose Contribution has been incorporated into the Work and who has authority to grant the permissions expressly granted by that Contributor.

**1.5. "You" or "Your"** means any individual or legal entity exercising rights under this Licence.

**1.6. "Derivative Work"** means a work based upon the Work in which modifications, adaptations or other changes create a copyrightable work under applicable law.

**1.7. "Distribution"** means making a copy of the Work or a Derivative Work available to another person or legal entity, whether for payment or without charge.

**1.8. "Patent Claim"** means a claim in a patent or patent application that may be asserted as an enforceable patent right under applicable law.

**1.9. "Contributor-Controlled Patent Claim"** means a Patent Claim that a Contributor owns or has sufficient legal authority to license, including authority to grant the permissions described in Section 3.

**1.10. "Project Steward"** means the individual or legal entity designated to administer the project. The Project Steward does not automatically own the Work or the intellectual property of Contributors.

**1.11. "Authorized Rights Holder"** means a person or legal entity that owns or has legally sufficient authorization to license the relevant copyright, patent, trademark or other intellectual property right.

**1.12. "Commercial Agreement"** means a separate written agreement between relevant parties providing additional commercial rights, services, warranties, support, compensation or obligations.

**1.13. "Additional Commercial Rights"** means rights that are not already granted to the recipient under this public Licence and that the offering party is legally authorized to grant.

**1.14. "Commercial Services"** means separately provided services such as technical support, maintenance, hosting, integration, training, consulting, service-level commitments and other agreed services.

**1.15. "Commercial Royalty"** means compensation payable under a separate written Commercial Agreement for Additional Commercial Rights or other specifically identified commercial subject matter. It does not include payment for exercising the public permissions granted under this Licence.

**1.16. "Third-Party Material"** means any software, library, dataset, documentation, asset or other material whose relevant intellectual property rights are owned or controlled by someone other than the Licensor.

**1.17. "Applicable Law"** means the laws and legally binding rules applicable to the relevant parties, rights and activities.

---

# PART II — PUBLIC COPYRIGHT AND PATENT PERMISSIONS

## 2. Copyright Licence

**2.1. Grant.** Subject to compliance with this Licence, each Licensor grants You a worldwide, non-exclusive, royalty-free, perpetual and irrevocable copyright licence to:

a. Use the Work for any lawful purpose;

b. Reproduce the Work;

c. Study and inspect the Work;

d. Modify, adapt and create Derivative Works;

e. Distribute copies of the Work;

f. Distribute modified and unmodified versions;

g. Publicly display and perform the Work where applicable;

h. Include the Work in commercial and non-commercial products and services; and

i. Sublicense the permissions necessary to distribute the Work and Derivative Works under this Licence.

**2.2. Forms of use.** These permissions apply to source-code and object-code forms, including compiled, executable and otherwise transformed forms.

**2.3. No field-of-use restriction.** The Licence does not restrict use based on industry, business model, profession, research field or intended commercial purpose.

**2.4. No public usage royalty.** You are not required to pay a royalty, subscription, licence fee or usage-based charge solely to exercise the permissions granted by this public Licence.

**2.5. Ownership retained.** Copyright and other ownership rights in the Work remain with their respective owners. This Licence grants permissions; it does not transfer ownership.

**2.6. Independent modifications.** You retain ownership of original copyrightable material independently created by You, subject to the rights of other parties in the original Work and any incorporated Third-Party Material.

**2.7. No obligation to publish.** You are not required by this Licence to publish Your modifications, disclose Your source code or contribute modifications back to the project.

## 3. Express Patent Licence

**3.1. Grant by each Contributor.** Each Contributor, individually and only to the extent of its legal authority, grants You a worldwide, non-exclusive, royalty-free, perpetual and irrevocable patent licence to make, have made, use, offer to sell, sell, import and otherwise transfer the Work.

**3.2. Scope limitation.** This patent licence applies only to Contributor-Controlled Patent Claims that are necessarily infringed by:

a. The Contributor's Contribution considered by itself; or

b. The Contributor's Contribution in combination with the Work to which that Contribution was submitted or incorporated.

**3.3. No implied patent grant.** No patent permission is granted for:

a. Patent Claims that the Contributor does not own or have authority to license;

b. Independent products or technologies not covered by Section 3.2;

c. Modifications made independently by You that introduce patent infringement unrelated to the licensed Contribution; or

d. Patent Claims belonging to third parties who have not granted the necessary permissions.

**3.4. No patent ownership transfer.** This Section does not transfer ownership of any patent or patent application.

**3.5. No patent clearance guarantee.** No Contributor represents that the Work is free from third-party patent claims or that every patent potentially relevant to the Work has been identified.

**3.6. Contributor authority.** A Contributor grants only those patent permissions it is legally capable of granting. A submission does not create ownership or authority that the Contributor does not otherwise possess.

**3.7. Patent notices.** A Licensor may identify known relevant patent rights and their owners in accompanying documentation. Failure to identify a patent does not expand or reduce the permissions expressly granted under this Section.

## 4. Patent Litigation and Retaliation

**4.1. Covered patent action.** If You initiate patent litigation against a Contributor or another party alleging that the Work, or a Contribution incorporated into the Work, constitutes direct or contributory patent infringement, the patent licences granted to You under Section 3 for the Work subject to that action terminate on the date the action is formally filed.

**4.2. Scope of termination.** Termination under Section 4.1 affects the patent licences granted under this Licence for the relevant Work. It does not automatically terminate copyright permissions under Section 2.

**4.3. Defensive proceedings.** A compulsory counterclaim or other defensive patent response that You are legally required to bring in existing proceedings does not, by itself, trigger Section 4.1.

**4.4. Independent claims.** This Section does not prohibit You from bringing claims unrelated to the allegation that the Work or a Contribution infringes a patent.

**4.5. No expansion of rights.** This Section does not give a Contributor ownership of Your patents or authorize a Contributor to use Your patents outside rights independently granted by You.

**4.6. Applicable law.** The operation and enforceability of this Section remain subject to mandatory applicable law.

---

# PART III — DISTRIBUTION AND PROJECT OWNERSHIP

## 5. Redistribution and Attribution

**5.1. Permission to redistribute.** You may distribute the original Work or Derivative Works in source or object form, commercially or non-commercially.

**5.2. Licence inclusion.** You must provide a copy of this Licence to recipients of the Work or Derivative Works.

**5.3. Preservation of notices.** You must retain relevant copyright, patent, attribution and licence notices included with the original Work.

**5.4. Modification notices.** You must include a reasonable notice identifying material files or components that You have modified, where such identification is practicable.

**5.5. No false attribution.** You must not falsely claim that Your modifications were authored, approved or officially released by an original Contributor.

**5.6. No additional restrictions on public rights.** You must not impose additional terms that remove or restrict the permissions granted to recipients of the original Work under this Licence.

**5.7. Independent additions.** You may license Your independently created additions under different terms, provided those terms do not remove the rights recipients receive in the portions of the Work licensed under OPAL.

**5.8. Distribution charges.** You may charge for distributing copies, providing access, hosting, integration, installation or other services. Such charges do not create a royalty obligation to the original Licensor.

**5.9. No payment obligation for recipients.** A recipient may obtain and exercise the public permissions granted under this Licence without paying a royalty to You or the original Licensor.

## 6. Commercial Use and Dual Licensing

**6.1. Commercial use permitted.** You may use, modify, distribute, sell, host, integrate or otherwise commercially exploit the Work without obtaining a separate commercial licence.

**6.2. Optional commercial agreements.** An Authorized Rights Holder or the Project Steward acting with sufficient authorization may offer separate Commercial Agreements providing additional benefits, including:

a. Technical support;

b. Maintenance and update commitments;

c. Service-level agreements;

d. Custom development;

e. Integration services;

f. Training and consulting;

g. Express warranties;

h. Indemnification obligations;

i. Additional permissions over material for which the offering party has the necessary rights; and

j. Separately licensed proprietary components.

**6.3. Voluntary nature.** A Commercial Agreement is optional. Refusal to enter into one does not restrict the public permissions granted under this Licence.

**6.4. No retroactive withdrawal.** A Commercial Agreement cannot retroactively revoke, narrow or invalidate permissions already granted to You or downstream recipients under this Licence.

**6.5. Separate subject matter.** A Commercial Agreement may govern additional services, proprietary materials, additional intellectual property permissions or other agreed commercial subject matter outside the permissions already granted under this Licence.

**6.6. Alternative licensing authority.** The Project Steward may offer the Work or a Contribution under another licence only to the extent that it owns the relevant rights or has obtained sufficient written authorization from every relevant rights holder.

**6.7. No automatic relicensing authority.** This Licence alone does not appoint the Project Steward as the exclusive owner or unrestricted relicensor of Contributions.

**6.8. No public-use paywall.** The Project Steward must not make payment, registration, account creation or execution of a separate Commercial Agreement a condition for exercising the permissions granted by this public Licence.

**6.9. Independent commercial activity.** You may independently develop and sell products or services using the Work without sharing Your revenue with the original Licensor, unless You separately enter into an agreement covering Additional Commercial Rights or services.

## 7. Contributions and Ownership

**7.1. Contributor ownership.** Each Contributor retains ownership of its Contributions, subject to the permissions granted under this Licence and any separate written agreement.

**7.2. Permission to incorporate.** By intentionally submitting a Contribution for inclusion in the Work, the Contributor grants the rights necessary to reproduce, review, modify, incorporate and distribute that Contribution under this Licence, provided the Contributor has authority to grant those rights.

**7.3. No transfer by submission.** Submission of a Contribution does not transfer copyright, patent ownership or other intellectual property ownership to the Project Steward.

**7.4. Separate Contributor Agreement.** Any authority for the Project Steward to distribute a Contribution under alternative or proprietary licences must be obtained through a separate written Contributor Agreement or other legally sufficient authorization.

**7.5. Required scope of authorization.** A Contributor Agreement intended to permit alternative licensing must clearly identify:

a. The rights being granted;

b. Whether the grant is exclusive or non-exclusive;

c. The permitted licensing and sublicensing activities;

d. The duration and territory of the grant;

e. Whether the authorization covers future Contributions;

f. Whether the authorization permits royalty collection; and

g. Any limitations or conditions.

**7.6. No implied exclusivity.** Unless expressly agreed in writing, the Project Steward receives no exclusive ownership or exclusive licensing authority over a Contribution.

**7.7. Contributor representations.** A Contributor represents, to the best of its knowledge and authority, that it is entitled to submit the Contribution and grant the permissions it expressly grants.

**7.8. Third-party material.** A Contributor must identify known Third-Party Material included in a Contribution and must not knowingly submit material in violation of another party's rights.

**7.9. No automatic revenue entitlement.** A Contributor does not automatically acquire a right to receive a share of commercial revenue collected by the Project Steward. Such an entitlement must be expressly established in a separate written agreement.

---

# PART IV — THIRD-PARTY RIGHTS AND PROJECT IDENTITY

## 8. Third-Party Materials and Dependencies

**8.1. Separate licences.** Components, libraries, assets, datasets and other materials supplied by third parties remain subject to their own applicable licences.

**8.2. No automatic relicensing.** Inclusion of a Third-Party Material component in a distribution of the Work does not automatically place that component under OPAL.

**8.3. Notices.** Where known and reasonably practicable, the distributor must preserve or provide relevant third-party copyright and licence notices.

**8.4. Compatibility.** You are responsible for determining whether the licences governing Third-Party Materials permit Your intended combination, modification and distribution.

**8.5. No representation of third-party authority.** The Licensor does not claim to grant patent, copyright or other permissions on behalf of third parties unless expressly authorized.

**8.6. Independent obligations.** Any obligations arising from a third-party licence remain separate from the obligations created by this Licence.

## 9. Trademarks and Project Identity

**9.1. No trademark grant.** This Licence does not grant rights to use the Licensor's or Project Steward's trademarks, logos, service marks or trade names.

**9.2. Descriptive reference.** You may make reasonable factual references to the origin of the Work and identify the licence under which it is distributed.

**9.3. No endorsement.** You must not imply that the Licensor, Project Steward or a Contributor endorses Your product, service or modifications without permission.

**9.4. Independent branding.** You may identify Your modified version using Your own name, branding and project identity.

**9.5. Licence name.** Use of the OPAL name identifies the licence text and does not imply that a particular organization has certified, approved or endorsed a distribution.

---

# PART V — WARRANTIES AND LIABILITY

## 10. Warranty Disclaimer

**10.1. As-is provision.** Unless expressly agreed otherwise in writing or required by mandatory applicable law, the Work is provided on an "AS IS" and "AS AVAILABLE" basis.

**10.2. Disclaimer.** To the maximum extent permitted by applicable law, the Licensor and Contributors disclaim warranties and conditions, whether express, implied or statutory, including warranties of:

a. Merchantability;

b. Fitness for a particular purpose;

c. Accuracy;

d. Availability;

e. Non-infringement; and

f. Error-free or uninterrupted operation.

**10.3. No guaranteed performance.** No Contributor guarantees that the Work will satisfy Your requirements, operate without interruption or remain compatible with future systems.

**10.4. Separate warranties.** Any warranty expressly provided through a Commercial Agreement applies only according to that agreement and only against the party that undertook it.

**10.5. No implied enterprise obligation.** No Licensor is required to provide technical support, maintenance, updates or assistance unless separately agreed.

## 11. Limitation of Liability

**11.1. Exclusion.** To the maximum extent permitted by applicable law, no Licensor or Contributor shall be liable under this Licence for indirect, incidental, special, exemplary or consequential loss, including loss of profits, revenue, business opportunities, data or goodwill.

**11.2. General limitation.** To the maximum extent permitted by applicable law, no Licensor or Contributor shall be liable for damages arising from the use of, inability to use, modification of or distribution of the Work.

**11.3. Mandatory exceptions.** Nothing in this Licence excludes or limits liability to the extent that such exclusion or limitation is prohibited by mandatory applicable law.

**11.4. Separate contractual liability.** Liability expressly accepted under a separate Commercial Agreement is governed by that agreement, subject to applicable law.

**11.5. Independent responsibility.** A party that independently offers warranties, support, indemnities or other obligations does so on its own behalf and does not automatically bind other Contributors.

---

# PART VI — TERM AND TERMINATION

## 12. Term and Duration

**12.1. Public copyright permissions.** The copyright permissions granted under Section 2 are perpetual and irrevocable, subject to the conditions expressly stated in this Licence and applicable law.

**12.2. Patent permissions.** The patent permissions granted under Section 3 are perpetual and irrevocable, subject to Section 4 and applicable law.

**12.3. No automatic expiry.** The expiry of a Commercial Agreement does not cause the public permissions granted under this Licence to expire.

**12.4. No unilateral withdrawal.** A Licensor cannot withdraw permissions already validly granted merely because it later changes its business model, project ownership or distribution strategy.

**12.5. Future versions.** A rights holder may distribute future versions of the Work under different terms where it has authority to do so. This does not change the terms governing copies already distributed under this Licence.

**12.6. Separate commercial duration.** The duration, renewal and termination of Commercial Agreements are determined by those agreements and do not automatically alter the public Licence.

## 13. Termination and Reinstatement

**13.1. Material breach.** If You materially breach this Licence, the affected Licensor may give You written notice describing the breach and allowing thirty (30) days to remedy it, where the breach is capable of remedy.

**13.2. Termination after failure to cure.** If You fail to remedy a material breach within the stated period, the affected Licensor may terminate Your rights under this Licence in accordance with applicable law.

**13.3. Immediate action.** Where a breach is incapable of remedy or immediate action is legally necessary to protect rights, termination may occur to the extent permitted by applicable law.

**13.4. Scope.** Termination affects only the rights of the breaching party and the rights that the affected Licensor is legally entitled to terminate.

**13.5. Downstream recipients.** Termination of Your rights does not automatically terminate valid permissions previously granted to compliant downstream recipients who received the Work from You under this Licence.

**13.6. Reinstatement.** If Your rights terminate under Section 13.2, they are automatically reinstated when the breach is fully remedied, unless the affected Licensor has expressly and lawfully terminated those rights through a separate final notice.

**13.7. Accrued obligations.** Termination does not remove obligations or liabilities that accrued before termination.

**13.8. Survival.** Sections concerning ownership, disclaimers, limitations of liability, accrued obligations, interpretation and dispute resolution survive to the extent necessary to give them effect.

---

# PART VII — COMMERCIAL ROYALTIES AND REVENUE

## 14. Optional Commercial Royalties

**14.1. General permission.** An Authorized Rights Holder may enter into a separate written Commercial Agreement providing for royalties, licence fees, subscription payments, usage charges or other compensation in exchange for Additional Commercial Rights or separately provided Commercial Services.

**14.2. No public royalty.** No royalty, licence fee, revenue share or usage-based payment is required solely for exercising the permissions granted under this public Licence.

**14.3. No royalty on independent products.** A person or organization does not owe royalties to the Licensor merely because it develops, sells, hosts, integrates, distributes or earns revenue from an independent product or service that uses the Work under the public permissions.

**14.4. Permitted commercial royalty subject matter.** A separate Commercial Agreement may establish compensation for:

a. Separately licensed proprietary components;

b. Additional intellectual property permissions;

c. Proprietary modules or extensions;

d. Commercially licensed materials not distributed under this public Licence;

e. Additional patent or copyright permissions beyond those granted under this Licence, where legally available;

f. Enterprise support and maintenance;

g. Hosting, managed services and integration;

h. Custom development and consulting; or

i. Other specifically identified commercial rights or services.

**14.5. Voluntary acceptance.** A Commercial Royalty becomes payable only when the relevant party voluntarily enters into a valid Commercial Agreement covering the relevant rights or services.

**14.6. Alternative licensing.** An Authorized Rights Holder may offer the same copyrightable material under a separate alternative commercial licence where it owns or has sufficient authorization for the relevant rights. A recipient may choose to rely on the public permissions under this Licence instead, subject to their terms.

**14.7. No compulsory conversion.** A recipient who has lawfully obtained the Work under this public Licence cannot be compelled to convert to a paid commercial licence merely because the Project Steward introduces a commercial licensing programme.

**14.8. No retroactive royalties.** No Commercial Royalty may be imposed retroactively for activities already lawfully performed under the public permissions of this Licence.

**14.9. Rights-holder authority.** Only a party that owns or has sufficient legal authority over the relevant intellectual property may collect royalties for licensing that intellectual property.

**14.10. No automatic royalty sharing.** This Licence does not establish an automatic royalty entitlement for the Project Steward, Contributors, developers, maintainers or other participants. Any distribution of collected royalties must be governed by a separate written agreement or policy accepted by the relevant parties.

**14.11. No implied revenue share.** Revenue generated by a user, distributor or business through independent use of the Work does not create a royalty or revenue-sharing obligation unless that party separately agrees to one.

## 15. Commercial Agreement Requirements

**15.1. Written agreement.** A Commercial Agreement establishing royalties must be in writing and accepted by the relevant parties.

**15.2. Identification of rights.** The agreement must identify the specific Additional Commercial Rights or Commercial Services for which payment is required.

**15.3. Payment structure.** The agreement should specify, where applicable:

a. The royalty rate or fixed fee;

b. The calculation method;

c. The revenue or activity to which the payment applies;

d. The payment currency;

e. The reporting and payment schedule;

f. Applicable taxes;

g. The agreement duration;

h. Renewal and termination conditions; and

i. Any audit or verification rights.

**15.4. No ambiguity.** A royalty clause must not treat general use of the public Work as a chargeable event unless the payment relates to separately identified rights or services voluntarily accepted under the Commercial Agreement.

**15.5. No unauthorized collection.** A party must not claim royalties for intellectual property that it does not own or have sufficient authority to license.

**15.6. Disputes.** Disputes about royalties, calculations, reporting or payment under a Commercial Agreement are governed by that agreement and applicable law.

**15.7. Public Licence unaffected.** A Commercial Agreement cannot amend this public Licence for unrelated recipients or withdraw permissions already granted to them.

---

# PART VIII — GENERAL LEGAL PROVISIONS

## 16. No Additional Restrictions

**16.1. No restriction on public rights.** You must not impose legal or technical restrictions that prevent recipients from exercising the rights granted to them under this Licence.

**16.2. No compulsory commercial agreement.** You must not require recipients to sign a separate agreement or pay a fee as a condition of receiving the permissions granted under this Licence.

**16.3. Independent terms.** You may impose separate terms on services, independently developed materials or Additional Commercial Rights that You provide, provided those terms do not restrict the permissions granted for the original Work.

**16.4. No implied obligations.** This Licence does not impose an obligation to publish Your modifications, contribute code, provide support or disclose information about Your independent products.

## 17. Severability

**17.1. Invalid provision.** If any provision of this Licence is found invalid, unlawful or unenforceable by a competent court or authority, that provision shall be limited or severed to the minimum extent necessary.

**17.2. Remaining provisions.** The remaining provisions shall continue in effect to the maximum extent permitted by applicable law.

**17.3. No unintended expansion.** A court or authority should not interpret the invalidity of one provision as creating a broader permission or obligation that the parties did not grant or accept.

## 18. No Transfer of Ownership

**18.1. Retained rights.** Except for the permissions expressly granted, all copyright, patent, trademark and other intellectual property rights remain with their respective owners.

**18.2. No assignment.** Nothing in this Licence constitutes an assignment or transfer of intellectual property ownership.

**18.3. Independent rights.** You retain ownership of Your independently created modifications and additions, subject to the rights of others in the original Work and any Third-Party Material.

**18.4. No agency.** Nothing in this Licence creates a partnership, agency, employment, joint venture or fiduciary relationship between You and any Licensor or Contributor.

## 19. Entire Licence and Separate Agreements

**19.1. Entire public Licence.** This Licence sets out the public permissions and conditions applicable to the Work identified as being distributed under OPAL.

**19.2. Separate agreements.** A Commercial Agreement or Contributor Agreement is separate from this Licence and applies only to its parties and expressly covered subject matter.

**19.3. No amendment by private agreement.** A separate agreement between two parties cannot amend or withdraw the rights of unrelated recipients who rely on this public Licence.

**19.4. Written amendments.** An amendment to this Licence applies only where it is issued by an authorized rights holder and clearly identifies the amended text and the material to which it applies. It does not retroactively alter permissions already granted under an earlier text.

**19.5. No implied waiver.** Failure to enforce a provision on one occasion does not automatically waive the right to enforce it on another occasion.

## 20. Acceptance and Interpretation

**20.1. Exercise of rights.** By exercising permissions granted under this Licence, You agree to comply with its applicable conditions.

**20.2. No forced acceptance of additional terms.** You are not required to accept a separate Commercial Agreement to exercise the public permissions granted under this Licence.

**20.3. Interpretation.** This Licence shall be interpreted in accordance with its ordinary meaning, the rights expressly granted and the mandatory rules of applicable law.

**20.4. No expansion by implication.** No permission, ownership transfer or obligation shall be implied beyond what this Licence expressly provides, except where required by applicable law.

**20.5. Language.** The authoritative language of this Licence must be identified by the rights holder when publishing an official copy. Translations should identify whether they are legally authoritative or provided for convenience.

**20.6. Governing law and jurisdiction.** The governing law and competent courts, if selected, must be identified in a clearly published jurisdictional notice approved by the rights holder and reviewed for enforceability. No governing law or exclusive jurisdiction is created by this Section alone.

---

# PART IX — LICENCE IDENTIFICATION

## 21. Licence Application and Notices

**21.1. Identification.** A rights holder applying this Licence should include a copy of the complete OPAL text with the Work.

**21.2. Copyright notice.** The rights holder should identify the relevant copyright owner and applicable year in a copyright notice accompanying the Work.

**21.3. Recommended notice.**

"This project is distributed under the OPAL — Open Patent-Aware Licence. A copy of the Licence is included with this distribution."

**21.4. Third-party notices.** Any Third-Party Material licence notices should be included separately and clearly identified.

**21.5. No institutional affiliation.** The name OPAL does not imply affiliation with, endorsement by or authorization from any university, company, government or other institution.

**21.6. Official text.** The rights holder should identify the official text of the Licence and maintain an accessible copy alongside the licensed Work.

---

# END OF OPAL — OPEN PATENT-AWARE LICENCE

**Core licensing principle:** The public permissions granted under OPAL are free of usage royalties. Separate commercial compensation may be agreed for Additional Commercial Rights or Commercial Services, but cannot be imposed merely because someone uses the publicly licensed Work.

---

## OPAL Term Schedule (25 Years Free · 30–100 Years Paid)

| OPAL Licence Tier | Price | Configured Term Duration | Scope & Boundary |
| --- | --- | --- | --- |
| **OPAL Free (Public Lite)** | **$0 (Free)** | **25 Years** | Free public copyright & contributor-scoped patent permissions for evaluation, personal, and open usage |
| **OPAL Premium Developer** | **$9.99** | **30 Years** | Individual commercial certificate + Pro module access via Polar.sh / Gumroad |
| **OPAL Premium Business** | **$29.99** | **50 Years** | Team-wide internal commercial deployment rights + procurement documentation |
| **OPAL Premium Portfolio** | **$49.99** | **75 Years** | Portfolio-wide commercial certificate spanning Pro editions & standard industry bundles |
| **OPAL Premium Enterprise & Royalty** | **Custom / Negotiated** | **30–100 Years** | Organization-wide, OEM, or sublicensing contracts selectable from 30 to 100 years |

> **Statutory & Legal Notice:** Stated multi-decade durations (25-year OPAL Free and 30–100-year OPAL Premium terms) define the intended licensing schedule. Under copyright and patent law, no licence can extend an expired statutory patent right or override mandatory statutory limits in a recipient's jurisdiction; have qualified IP counsel review formal Enterprise/long-duration agreements prior to execution.
