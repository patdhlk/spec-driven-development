Treatments & Visits — Implementation
=====================================

Implementation records for :need:`FEAT_004` (treatments) and :need:`FEAT_005` (visits).

.. impl:: Treatment migration and seed data
   :id: IMPL_013
   :status: done
   :implemented_by: SPEC_013

   ``migrations/003_treatments.sql`` — 10 seed treatments with ailment code mappings.

.. impl:: Visit migration and seed data
   :id: IMPL_014
   :status: done
   :implemented_by: SPEC_014

   ``migrations/004_visits.sql`` — visits table with FK constraints and CHECK on status.
   6 seed visits spanning triage through resolved states.

.. impl:: Treatment and Visit model structs
   :id: IMPL_015
   :status: done
   :implemented_by: SPEC_015

   ``src/models.rs`` — ``Treatment``, ``Visit``, and ``DashboardStats`` structs added.

.. impl:: Treatment list route
   :id: IMPL_016
   :status: done
   :implemented_by: SPEC_016

   ``src/routes/treatments.rs::list`` — queries treatments, renders template.

.. impl:: Visit list route
   :id: IMPL_017
   :status: done
   :implemented_by: SPEC_017

   ``src/routes/visits.rs::list`` — JOIN query across visits, agents, ailments,
   treatments; renders visits_list.html.
