# EHD / ionic-wind heat transfer and cooling (checked)

Dec 7, 2026 research output, reviewed by the vps3 OpenBot final check on 15 Dec 2026: **PASS WITH FLAGS**.

## Summary

In a wind-tunnel EHD heat-transfer study, the maximum area-averaged Nusselt number increased by up to 47% over baseline (22.8%, 39.2% and 47.0% for electrode spacings of 1.0, 2.0 and 3.0 cm). An ionic-wind cooling system reduced LED chip pin temperature in a short time, with best cooling at 80 μm needle radius and 7.5 mm spacing.

## Verified findings

- **1. 基于IWC系统的功率型LED散热研究 / Heat Dissipation Research of High Power LED Based on IWC System — 《电子器件》 Chinese Journal of Electron Devices, editorial office Southeast University, Nanjing — Needles-net ionic wind cooling (IWC) system for high-power LED chip cooling: best-cooling geometry and 3 W corona power temperature reduction — measured result as printed; not an operator conclusion.**
  - Quote: "Chinese (as printed): “结果表明：IWC系统的散热效果显著，针电极曲率半径为80 μm、针电极间距为7.5mm时，散热效果最佳；电晕功率为3W时，IWC系统能在较短时间内降低LED芯片引脚温度。” English (as printed on page): “The results indicate that the ionic wind has good cooling performance for high power LED chip. Cooling device in this paper can achieve the best cooling effect under 80μm tip radius of curvature and 7.5mm needle spacing. It is also found that when the corona power is 3 W, the chip pin temperature can be reduced in a short time.”"
  - Conditions: Device/population: “针-网”式离子风散热 (needles-net type IWC) system applied to high-power LED chip; measurement by infrared thermal imager (红外热像仪) of temperature distribution under ionic-wind enhanced heat transfer. Best effect: 针电极曲率半径为80 μm / 80μm tip radius of curvature; 针电极间距为7.5mm / 7.5mm needle spacing. Corona power: 电晕功率为3W / 3 W. Units exactly as printed: μm, mm, W.
  - Opened: abstract only
  - Limits: No null or negative result stated in the abstract. No quantified temperature-drop magnitude is printed (“reduced in a short time”, no ℃ value). Single “针-网” generator geometry only; lab experimental study of one LED chip package.
  - Source: [NOT FOUND (opened abstract page prints title, abstract, keywords; no author line captured)](https://chinaelectrondevices.seu.edu.cn/ch/reader/view_abstract.aspx?file_no=dz17000250&flag=1)
- **2. Parametric study of electrohydrodynamic flow and heat transfer in a wind tunnel using thermochromic liquid crystals and smoke tracing — Scientific Reports 16, Article number: 33331 (2026), Published 22 July 2026, DOI 10.1038/s41598-026-59585-6 — EHD-enhanced heat transfer in a vertical air channel: area-averaged Nusselt-number enhancement vs no-EHD baseline — measured result as printed; not an operator conclusion.**
  - Quote: "“The maximum area-averaged Nusselt number increases by up to 47% compared to the baseline case.” “For electrode spacings (L) of 1.0, 2.0, and 3.0 cm, the Nusselt number increases by up to 22.8%, 39.2%, and 47.0%, respectively.” “The single-electrode configuration (E = 1) achieves a maximum heat transfer enhancement of 14.4% relative to the baseline case.” “The baseline case without EHD yields an area-averaged Nusselt number of approximately Nu ≈ 33.”"
  - Conditions: Vertical air channel in wind tunnel 15 cm × 15 cm × 120 cm H; constant heat input 2 W; voltages 2500, 5000, 7500, 10,000 V; single electrode (E = 1) and dual electrodes (E = 2); electrode spacing L = 1.0, 2.0, 3.0 cm; electrode-to-ground gap fixed at 2.0 cm; air inlet 25 °C; each data point tested 2–3 times; heat transfer surface 15 × 30 cm²; baseline = no EHD; Ra ≈ 6 × 10^6. Units exactly as printed.
  - Opened: full text (open access)
  - Limits: “at low voltage, the addition of a second electrode yields limited improvement unless sufficient spacing (L ≥ 2.0 cm) is provided”; single-electrode enhancement localized/sharp-peaked only; enhancement ratio 1.18 to 1.47 “appears lower than some previously reported values”; caveat as printed: local enhancement near the electrode “can be significantly higher” but “averaging over the full surface inherently reduces the reported overall enhancement ratio… more conservative and realistic assessment of system-level performance”.
  - Source: [K. Wongcharee, D. Chutrakul, N. Maruyama, T. Shoon Wai, M. Hirota, V. Chuwattanakul & S. Eiamsa-ard (page shows “& …”, i.e., further authors)](https://www.nature.com/articles/s41598-026-59585-6)

## Review flags (vps3 OpenBot final check, 15 Dec 2026)

**## Contradictions**
- None found between the extract and the cited pages, and none inside the extract. The extract correctly reports the entry-1 result as qualitative (no temperature magnitude) and reports entry-2’s caveats (localized vs. area-averaged, 1.18–1.47 lower than some prior reports).
**## Citation problems**
- Entry 1: authors, year, volume/issue, DOI/PMID not shown on the abstract page (extract marks authors as NOT FOUND, which is accurate). The page identifies the journal as 电子器件 (Chinese Journal of Electron Devices) but full bibliographic metadata is incomplete in the extract/page view. Minor metadata gap; does not affect the verified claim content.
- Entry 2: author list is partially elided on the page (“V. Chuwattanakul & … S. Eiamsa-ard”); the extract names these authors and notes the ellipsis, but the full author list was not fully visible/verified from the page view. All named authors, title, journal (Scientific Reports 16), article number (33331), published date (22 July 2026), and DOI (10.1038/s41598-026-59585-6) match. Minor metadata incompleteness only.
**## Scope**
- Entry 1: scoped to a needles-net IWC system on a high-power LED chip (lab test, infrared thermography). The extract does not overstate to other geometries or quantify an unreported temperature drop. Scope is appropriate.
- Entry 2: scoped to a vertical air channel/wind tunnel (15×15×120 cm), constant 2 W heat input, natural-convection-dominated baseline (Ra ≈ 6×10^6), specific electrode configurations/spacings/voltages. The extract reports area-averaged results and includes the paper’s own conservatism caveat. No overgeneralization detected.
- Overall: both entries are literature-measured results as printed; no operator conclusions added. The “NOT FOUND / not opened” notes for skipped n=1/n=3 sources are transparently stated in the extract notes.
