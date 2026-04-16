Roadmap
=======

Planned features in delivery order. Each feature is a ``.. feature::``
directive linked to the decisions that constrain it.

.. feature:: Hello Actix
   :id: FEAT_001
   :status: in_progress
   :constrains: DEC_001, DEC_002

   Basic Actix-web server with a single route returning an HTML page.
   Validates that the Rust toolchain and project structure work end to end.

.. feature:: Base Layout
   :id: FEAT_002
   :status: planned
   :constrains: DEC_003, DEC_004

   Askama layout template with header, main, and footer sections.
   PicoCSS integration for responsive styling.

.. feature:: Agent List and Detail
   :id: FEAT_003
   :status: planned
   :constrains: DEC_005, DEC_006

   SQLite database with agents table. Migration, seed data, list page
   showing all agents, and detail page for a single agent.

.. feature:: Ailments and Treatments Catalog
   :id: FEAT_004
   :status: planned
   :constrains: DEC_005, DEC_006

   Ailments and treatments tables with many-to-many relationships.
   List pages for browsing the catalog.

.. feature:: Visit Workflow
   :id: FEAT_005
   :status: planned
   :constrains: DEC_005

   Visit booking form, triage state machine, diagnosis, prescription,
   and follow-up tracking.

.. feature:: Dashboard
   :id: FEAT_006
   :status: planned

   Summary statistics page showing agent population health, ailment
   trends, and treatment effectiveness.
