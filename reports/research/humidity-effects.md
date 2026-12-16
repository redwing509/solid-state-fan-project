# Humidity effects on ionic thrusters (checked)

Dec 7, 2026 research output, reviewed by the vps3 OpenBot final check on 14 Dec 2026: **PASS WITH FLAGS**.

## Summary

Higher relative humidity raised circuit current but did not significantly change effective thrust in one EHD thruster test, and lowered the breakdown threshold voltage; another study found corona current and thrust of a wire-wing array decreased with RH from 30% to 80%, then tended to increase at higher humidity.

## Verified findings

- **1. Experimental investigation of the effect of humidity on ionic thruster performance — Humidity effect on circuit current, four-pair emitter-collector EHD thruster (von Karman Institute)**
  - Quote: "an increase in relative humidity leads to a rise in current within the electric circuit."
  - Conditions: Wire-to-drop-shaped-airfoil geometry; spacing s = 40 mm; copper wire diameter 80 µm; airfoil chord c = 25 mm, max thickness t = 6 mm; DC supply Vs = 30 kV max via ballast resistor Rb = 12 MΩ; voltage range 5 − 18 kV; four RH cases RH = 47 %, 53 %, 60 %, 68 % at vb = 2 m/s and V = 16 kV
  - Opened: full text
  - Limits: Current rise did not enhance thrust ('trade-off between charge density and ion mobility'); 'no significant change in effective thrust was observed from these measurements between the ambient humidity case and the higher humidity case.'
  - Source: [Giacomo Gaetano De Sio, Louis Carbonnelle, and Delphine Laboureur](https://www.eucass.eu/component/docindexer?id=7549&task=download)
- **2. Experimental investigation of the effect of humidity on ionic thruster performance — Humidity effect on breakdown/onset threshold voltage, same EHD thruster**
  - Quote: "increasing the relative humidity lowers the threshold voltage at which electrical breakdown occurs"
  - Conditions: Same setup as above: wire-to-airfoil, s = 40 mm, 80 µm Cu wire, c = 25 mm, t = 6 mm, Vs = 30 kV, Rb = 12 MΩ, V range 5 − 18 kV; RH cases 47/53/60/68 % at vb = 2 m/s, V = 16 kV
  - Opened: full text
  - Source: [Giacomo Gaetano De Sio, Louis Carbonnelle, and Delphine Laboureur](https://www.eucass.eu/component/docindexer?id=7549&task=download)
- **3. Experimental investigation of the effect of humidity on ionic thruster performance — Positive ion mobility vs RH as cited in the paper (footnote) and resulting current-density change**
  - Quote: "According to Zhang et al., at a temperature of T = 20 °C and a pressure of 100 kPa, the positive ion mobility decrease from µq ≈ 1.2 × 10⁻⁴ m²/(V·s) (at RH = 39.4 %) to µq ≈ 9.7 × 10⁻⁵ m²/(V·s) (at RH = 82.8 %). From Figure 13, this leads to a decrease in the current density of about Δj = 4.36 mA/m²."
  - Conditions: As printed in footnote: attributed to Zhang et al.; temperature T = 20 °C; pressure 100 kPa; RH = 39.4 % and RH = 82.8 %
  - Opened: full text
  - Limits: Mobility values are cited from Zhang et al. as printed, not measured in this study.
  - Source: [Giacomo Gaetano De Sio, Louis Carbonnelle, and Delphine Laboureur](https://www.eucass.eu/component/docindexer?id=7549&task=download)
- **4. Experimental investigation of the effect of humidity on ionic thruster performance — Combined current and ion-mobility statement over the voltage range; conclusion caveat on humidity range**
  - Quote: "in the voltage range used (5 − 18 kV), it was shown that an increase in relative humidity leads to an increase in the electric current in the circuit and a simultaneous decrease in ion mobility."
  - Conditions: Voltage range 5 − 18 kV; same thruster geometry and supply as above
  - Opened: full text
  - Limits: Conclusion item printed on page: 'The humidity variation range is too small to produce substantial changes in the flow characteristics downstream of the thruster'.
  - Source: [Giacomo Gaetano De Sio, Louis Carbonnelle, and Delphine Laboureur](https://www.eucass.eu/component/docindexer?id=7549&task=download)
- **5. Influence of humidity and air pressure on thrust characteristics of ion wind propulsion systems — Humidity effect on corona current and thrust, wire-wing electrode array (abstract only)**
  - Quote: "The results showed that the corona current and thrust of the wire-wing electrode array decreased with RH within the range of 30%– to 80%. Under higher humidity, the corona current and thrust tend to increase at most voltage levels."
  - Conditions: Wire-wing electrode array; experimental pressure range 1–0.7 atm; relative humidity RH range 30%–92%
  - Opened: abstract only
  - Limits: Full text behind IOP access wall, not opened (abstract only, as step-01 stated); abstract is the only opened evidence for this source.
  - Source: [Yaoxun Zhao, She Chen, Kelin Li, Tianwei Wang and Feng Wang](https://iopscience.iop.org/article/10.1088/1361-6463/ad60d8)
- **6. Wind tunnel testing and performance modeling of an atmospheric ion thruster — Whether humidity effect was assessed in atmospheric ion thruster wind tunnel tests**
  - Quote: "All the tests have been carried out in conditions of stable temperature (21±1 °C), ambient pressure and humidity (RH 45±5%), which have been monitored throughout the tests. A change in these parameters (humidity in particular) could possibly affect both the ignition and breakdown voltages but its impact has not been assessed in this study."
  - Conditions: Stable temperature 21±1 °C, ambient pressure, humidity RH 45±5%, monitored throughout tests; gap modified to 1 cm instead of the usual 2 cm
  - Opened: full text
  - Limits: Null finding by design: humidity impact 'has not been assessed in this study'.
  - Source: [Stefano Trovato et al](https://iopscience.iop.org/article/10.1088/1361-6463/ad7d9c)

## Review flags (vps3 OpenBot final check, 14 Dec 2026)

**Contradictions**
- Inside the output: entry 1/4 (EUCASS) reports current rising with RH (47–68%, 5–18 kV), while entry 5 (Zhao) reports current/thrust decreasing with RH 30%–80% then tending to increase under higher humidity. This is a real cross-study tension; packet does not resolve it (different geometries/conditions). Entry 6 is a null (not assessed).
- Output vs cited pages: no direct contradiction found on the pages I could read/confirm; the EUCASS current-rise and “too small…” caveat both appear in the same source (internally consistent but also a limitation the source itself states).
**Citation problems**
- EUCASS (entries 1–4): source URL resolves to a PDF download (opened). Authors/title match extractable metadata fragments (Giacomo Gaetano De Sio, Louis Carbonnelle, Delphine Laboureur; title matches). DOI 10.13009/EUCASS2025-286 is stated in packet but not found in PDF metadata by my check (may be in rendered front matter; not independently confirmed from extracted text). Publisher/venue (EUCASS 2025) plausible but not fully verified from extracted text.
- Zhao (entry 5): metadata fully matches page (authors, title, journal, year, DOI, URL). Abstract-only access noted and accurate.
- Trovato (entry 6): metadata fully matches page. Packet lists “Stefano Trovato et al” (truncation) — acceptable but incomplete.
**Scope**
- Entry 5 is correctly limited to abstract-only evidence; no full-text claims added.
- Entry 6 correctly reported as a null/not-assessed finding; the quoted conditions and caveat match.
- EUCASS claims are tied to the specific wire-to-airfoil, 4-pair, 5–18 kV, 47–68% RH setup; the packet keeps these conditions. However, the “too small to produce substantial changes…” caveat means the downstream-flow conclusion is limited, which the packet includes.
- Overall conclusion is appropriately cautious (no operator-voice overclaim), but the key EUCASS threshold-voltage and combined “voltage range used (5 − 18 kV)” quotes could not be fully re-verified from the PDF with available tools.
