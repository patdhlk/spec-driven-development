Treatments & Visits — Requirements
===================================

Requirements for :need:`FEAT_005` (Visit Workflow) and
:need:`FEAT_004` (Ailments and Treatments Catalog) — treatments side.

Treatments
----------

.. req:: Browse treatment catalog
   :id: REQ_011
   :status: open
   :priority: high
   :requires: FEAT_004

   The application must show a table of all treatments with name,
   description, and targeted ailment codes.

.. req:: Seed data for treatments
   :id: REQ_012
   :status: open
   :priority: medium
   :requires: FEAT_004

   The database must include 10 seed treatments mapped to ailment codes
   for demonstration purposes.

Visits
------

.. req:: View all clinic visits
   :id: REQ_013
   :status: open
   :priority: high
   :requires: FEAT_005

   The application must show a log of all visits with agent name, ailment
   name, assigned treatment, status, follow-up state, and date.

.. req:: Visit status state machine
   :id: REQ_014
   :status: open
   :priority: high
   :requires: FEAT_005

   Each visit must progress through statuses: triage, diagnosis,
   prescription, follow_up. Follow-up state may be resolved, ongoing,
   or escalated.

.. req:: Visit references agent, ailment, and treatment
   :id: REQ_015
   :status: open
   :priority: high
   :requires: FEAT_005

   Each visit must be linked to an agent and an ailment. Treatment
   assignment is optional (may be null until prescription stage).

.. req:: Seed data for visits
   :id: REQ_016
   :status: open
   :priority: medium
   :requires: FEAT_005

   The database must include seed visits spanning multiple statuses and
   agents for demonstration purposes.
