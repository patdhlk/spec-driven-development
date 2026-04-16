Dashboard — Plan
================

Specifications for :need:`FEAT_006`.

Group 1: Models
---------------

.. spec:: DashboardStats struct
   :id: SPEC_018
   :status: draft
   :specified_by: REQ_017, REQ_018

   ``src/models.rs`` defines ``DashboardStats`` with fields:
   ``total_agents``, ``total_visits``, ``active_visits``,
   ``resolved_visits``, and ``top_ailments: Vec<(String, i64)>``.

Group 2: Routes and Templates
------------------------------

.. spec:: Dashboard route and template
   :id: SPEC_019
   :status: draft
   :specified_by: REQ_017, REQ_018, REQ_019

   ``GET /dashboard`` runs aggregate queries against the database and
   renders ``dashboard.html`` showing stat cards in a grid and a top
   ailments table.

.. spec:: Updated layout with dashboard nav link
   :id: SPEC_020
   :status: draft
   :specified_by: REQ_019

   ``layout.html`` nav bar includes links for Treatments, Visits, and
   Dashboard in addition to the existing Agents and Ailments links.
