Dashboard — Implementation
==========================

Implementation records for :need:`FEAT_006`.

.. impl:: DashboardStats struct
   :id: IMPL_018
   :status: done
   :implemented_by: SPEC_018

   ``src/models.rs`` — ``DashboardStats`` with aggregate fields and
   ``top_ailments: Vec<(String, i64)>``.

.. impl:: Dashboard route
   :id: IMPL_019
   :status: done
   :implemented_by: SPEC_019

   ``src/routes/dashboard.rs::index`` — runs COUNT queries and top ailments
   GROUP BY, renders dashboard.html with stat cards.

.. impl:: Updated layout with full nav
   :id: IMPL_020
   :status: done
   :implemented_by: SPEC_020

   ``src/templates/layout.html`` — nav extended with Treatments, Visits,
   and Dashboard links.
