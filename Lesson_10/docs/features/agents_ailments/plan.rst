Agents & Ailments — Plan
========================

Specifications for :need:`FEAT_003` and :need:`FEAT_004`.

Group 1: Database
-----------------

.. spec:: Agent migration and seed data
   :id: SPEC_005
   :status: draft
   :specified_by: REQ_007, REQ_010

   ``migrations/001_agents.sql`` creates the ``agents`` table and inserts
   5 seed agents with diverse models and frameworks.

.. spec:: Ailment migration and seed data
   :id: SPEC_006
   :status: draft
   :specified_by: REQ_008, REQ_009, REQ_010

   ``migrations/002_ailments.sql`` creates the ``ailments`` and
   ``agent_ailments`` tables. Inserts 10 ailments and assigns 2 per agent.

.. spec:: Database initialization module
   :id: SPEC_007
   :status: draft
   :specified_by: REQ_007

   ``src/db.rs`` opens an SQLite connection and runs all SQL files from
   ``migrations/`` in alphabetical order on startup.

Group 2: Models
---------------

.. spec:: Agent and Ailment structs
   :id: SPEC_008
   :status: draft
   :specified_by: REQ_005, REQ_006, REQ_008

   ``src/models.rs`` defines ``Agent``, ``Ailment``, and
   ``AgentWithAilments`` structs with Serialize derives.

Group 3: Routes and Templates
-----------------------------

.. spec:: Agent list route and template
   :id: SPEC_009
   :status: draft
   :specified_by: REQ_005

   ``GET /agents`` queries all agents and renders ``agents_list.html``
   with a table showing name (as link), model, framework, date.

.. spec:: Agent detail route and template
   :id: SPEC_010
   :status: draft
   :specified_by: REQ_006

   ``GET /agents/{id}`` queries agent + ailments and renders
   ``agent_detail.html`` with profile and ailment table.

.. spec:: Ailment list route and template
   :id: SPEC_011
   :status: draft
   :specified_by: REQ_008

   ``GET /ailments`` queries all ailments and renders
   ``ailments_list.html`` with code, name, severity, description.

.. spec:: Shared layout template
   :id: SPEC_012
   :status: draft
   :specified_by: REQ_005, REQ_008

   ``layout.html`` base template with navigation (Home, Agents, Ailments),
   PicoCSS, and responsive viewport meta tag.
