Agents & Ailments — Validation
==============================

Test cases for :need:`FEAT_003` and :need:`FEAT_004`.

Automated
---------

.. test:: Agents list returns 200 with seed data
   :id: TC_004
   :status: draft
   :test_type: automated
   :verified_by: SPEC_009

   ``GET /agents`` returns 200 and body contains all 5 seed agent names.

.. test:: Agent detail shows ailments
   :id: TC_005
   :status: draft
   :test_type: automated
   :verified_by: SPEC_010

   ``GET /agents/1`` returns 200 and body contains the agent's diagnosed
   ailment codes.

.. test:: Ailments list shows full catalog
   :id: TC_006
   :status: draft
   :test_type: automated
   :verified_by: SPEC_011

   ``GET /ailments`` returns 200 and body contains all 10 ailment codes.

.. test:: Unknown agent returns 404
   :id: TC_007
   :status: draft
   :test_type: automated
   :verified_by: SPEC_010

   ``GET /agents/999`` returns 404.

Manual
------

.. test:: Navigation works across pages
   :id: TC_008
   :status: draft
   :test_type: manual
   :verified_by: SPEC_012

   Click through Home -> Agents -> Agent Detail -> Back -> Ailments.
   All links work. Layout is consistent. PicoCSS responsive on mobile.
