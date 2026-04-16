Hello Actix — Validation
========================

Test cases for verifying :need:`FEAT_001` implementation.

Automated
---------

.. test:: Project compiles with no warnings
   :id: TC_001
   :status: draft
   :test_type: automated
   :verified_by: SPEC_004

   Run ``cargo build`` and ``cargo clippy``. Both must complete with zero
   warnings and zero errors.

.. test:: Server starts and responds to GET /
   :id: TC_002
   :status: draft
   :test_type: automated
   :verified_by: SPEC_002, SPEC_003

   Start the server, send ``GET http://127.0.0.1:8080/``, and assert the
   response status is 200 and the body contains "AgentClinic".

Manual
------

.. test:: Home page displays clinic branding
   :id: TC_003
   :status: draft
   :test_type: manual
   :verified_by: SPEC_003

   Open ``http://127.0.0.1:8080/`` in a browser. Verify the page shows
   the AgentClinic name, a tagline, and a welcome message. The page should
   look intentional, not like a raw HTML dump.
