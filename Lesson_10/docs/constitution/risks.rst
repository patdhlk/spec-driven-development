Risks
=====

Identified risks and their mitigations.

.. needtable::
   :types: risk
   :style: table
   :columns: id;title;status;severity

.. risk:: No automated test coverage
   :id: RISK_001
   :status: mitigated
   :severity: major
   :mitigates: REQ_001, REQ_002, REQ_003, REQ_004

   Without tests, regressions can ship undetected. Mitigated by adding
   cargo test with integration tests in this replanning phase.

.. risk:: No responsive design
   :id: RISK_002
   :status: mitigated
   :severity: minor
   :mitigates: REQ_004

   40% of users may be on mobile. Mitigated by PicoCSS (inherently
   responsive) and adding a viewport meta tag to the template.

.. risk:: Single-file architecture won't scale
   :id: RISK_003
   :status: identified
   :severity: major

   As features grow, ``src/main.rs`` will become unwieldy. Plan to split
   into modules (routes, models, db) in the next feature phase.
