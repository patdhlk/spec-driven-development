Treatments & Visits — Validation
=================================

Test cases for :need:`FEAT_004` (treatments) and :need:`FEAT_005` (visits).

Automated
---------

.. test:: Treatments list returns 200 with seed data
   :id: TC_009
   :status: draft
   :test_type: automated
   :verified_by: SPEC_016

   ``GET /treatments`` returns 200 and body contains all 10 seed treatment
   names.

.. test:: Visits list returns 200 with joined data
   :id: TC_010
   :status: draft
   :test_type: automated
   :verified_by: SPEC_017

   ``GET /visits`` returns 200 and body contains agent names and ailment
   names (joined from foreign keys).

.. test:: Visit with null treatment shows dash
   :id: TC_011
   :status: draft
   :test_type: automated
   :verified_by: SPEC_017

   A visit with no treatment assigned shows "-" in the treatment column
   rather than an error or blank.

Manual
------

.. test:: Navigation to treatments and visits works
   :id: TC_012
   :status: draft
   :test_type: manual
   :verified_by: SPEC_016, SPEC_017

   Navigate to /treatments and /visits via nav links. Both pages load
   correctly with seed data displayed in tables.
