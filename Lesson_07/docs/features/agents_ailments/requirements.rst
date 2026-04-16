Agents & Ailments — Requirements
================================

Requirements for :need:`FEAT_003` (Agent List and Detail) and
:need:`FEAT_004` (Ailments and Treatments Catalog).

Agents
------

.. req:: List all registered agents
   :id: REQ_005
   :status: open
   :priority: high
   :requires: FEAT_003

   The application must show a paginated list of all registered agents
   with their name, model, framework, and registration date.

.. req:: View agent detail with ailments
   :id: REQ_006
   :status: open
   :priority: high
   :requires: FEAT_003

   Clicking an agent must show their full profile including all diagnosed
   ailments.

.. req:: SQLite database with migrations
   :id: REQ_007
   :status: open
   :priority: high
   :requires: FEAT_003

   Agent data must persist in SQLite. Database schema must be managed via
   SQL migration files applied on startup.

Ailments
--------

.. req:: Browse ailment catalog
   :id: REQ_008
   :status: open
   :priority: high
   :requires: FEAT_004

   The application must show a table of all ailments with code, name,
   severity, and description.

.. req:: Many-to-many agent-ailment relationship
   :id: REQ_009
   :status: open
   :priority: medium
   :requires: FEAT_004

   An agent can have multiple ailments and an ailment can affect multiple
   agents. This relationship must be tracked in the database.

.. req:: Seed data for agents and ailments
   :id: REQ_010
   :status: open
   :priority: medium
   :requires: FEAT_003, FEAT_004

   The database must include seed data: 5 agents and 10 ailments with
   pre-assigned ailment relationships for demonstration.
