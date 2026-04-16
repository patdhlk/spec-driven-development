Treatments & Visits — Plan
==========================

Specifications for :need:`FEAT_004` (treatments) and :need:`FEAT_005` (visits).

Group 1: Database
-----------------

.. spec:: Treatment migration and seed data
   :id: SPEC_013
   :status: draft
   :specified_by: REQ_011, REQ_012

   ``migrations/003_treatments.sql`` creates the ``treatments`` table with
   ``id``, ``name``, ``description``, and ``target_ailments`` (JSON array).
   Inserts 10 seed treatments covering all ailment codes.

.. spec:: Visit migration and seed data
   :id: SPEC_014
   :status: draft
   :specified_by: REQ_013, REQ_014, REQ_015, REQ_016

   ``migrations/004_visits.sql`` creates the ``visits`` table with
   foreign keys to ``agents``, ``ailments``, and ``treatments``.
   Status CHECK constraint enforces valid states. Inserts 6 seed visits.

Group 2: Models
---------------

.. spec:: Treatment and Visit structs
   :id: SPEC_015
   :status: draft
   :specified_by: REQ_011, REQ_013, REQ_015

   ``src/models.rs`` defines ``Treatment`` and ``Visit`` structs.
   ``Visit`` uses agent_name, ailment_name, treatment_name (Option<String>)
   from JOINs rather than raw foreign key IDs.

Group 3: Routes and Templates
-----------------------------

.. spec:: Treatment list route and template
   :id: SPEC_016
   :status: draft
   :specified_by: REQ_011

   ``GET /treatments`` queries all treatments ordered by name and renders
   ``treatments_list.html`` showing name, description, and target ailments.

.. spec:: Visit list route and template
   :id: SPEC_017
   :status: draft
   :specified_by: REQ_013, REQ_014

   ``GET /visits`` queries visits via JOIN with agents, ailments, and
   treatments. Renders ``visits_list.html`` with agent, ailment, treatment,
   status, follow-up state, and date columns.
