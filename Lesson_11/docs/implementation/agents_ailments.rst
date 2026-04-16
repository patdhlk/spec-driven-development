Agents & Ailments — Implementation
===================================

Implementation records for :need:`FEAT_003` and :need:`FEAT_004`.

.. impl:: Agent migration and seed data
   :id: IMPL_005
   :status: done
   :implemented_by: SPEC_005

   ``migrations/001_agents.sql`` — 5 seed agents.

.. impl:: Ailment migration and seed data
   :id: IMPL_006
   :status: done
   :implemented_by: SPEC_006

   ``migrations/002_ailments.sql`` — 10 ailments, ``agent_ailments`` junction.

.. impl:: Database initialization
   :id: IMPL_007
   :status: done
   :implemented_by: SPEC_007

   ``src/db.rs`` — ``init_db()`` opens SQLite, runs migrations in order.

.. impl:: Model structs
   :id: IMPL_008
   :status: done
   :implemented_by: SPEC_008

   ``src/models.rs`` — ``Agent``, ``Ailment``, ``AgentWithAilments``.

.. impl:: Agent list route
   :id: IMPL_009
   :status: done
   :implemented_by: SPEC_009

   ``src/routes/agents.rs::list`` — queries agents, renders template.

.. impl:: Agent detail route
   :id: IMPL_010
   :status: done
   :implemented_by: SPEC_010

   ``src/routes/agents.rs::detail`` — queries agent + ailments via JOIN.

.. impl:: Ailment list route
   :id: IMPL_011
   :status: done
   :implemented_by: SPEC_011

   ``src/routes/ailments.rs::list`` — queries ailments, renders template.

.. impl:: Shared layout template
   :id: IMPL_012
   :status: done
   :implemented_by: SPEC_012

   ``src/templates/layout.html`` — nav, PicoCSS, responsive.
