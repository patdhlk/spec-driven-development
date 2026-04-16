Dashboard — Validation
======================

Test cases for :need:`FEAT_006`.

Automated
---------

.. test:: Dashboard returns 200 with stats
   :id: TC_013
   :status: draft
   :test_type: automated
   :verified_by: SPEC_019

   ``GET /dashboard`` returns 200. Body contains agent count and visit
   count from seed data.

.. test:: Top ailments table is populated
   :id: TC_014
   :status: draft
   :test_type: automated
   :verified_by: SPEC_019

   ``GET /dashboard`` body contains at least one ailment name from the
   seed visits in the top ailments section.

Manual
------

.. test:: Dashboard nav link works from every page
   :id: TC_015
   :status: draft
   :test_type: manual
   :verified_by: SPEC_020

   Navigate to /, /agents, /ailments, /treatments, /visits and confirm
   the Dashboard nav link is present and functional on each page.
