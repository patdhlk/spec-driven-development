Hello Actix — Plan
==================

Specifications for implementing :need:`FEAT_001`. Each spec links to the
requirement it fulfills.

Group 1: Project Scaffold
-------------------------

.. spec:: Cargo project with Actix-web dependency
   :id: SPEC_001
   :status: approved
   :specified_by: REQ_001, REQ_002

   Create ``Cargo.toml`` with actix-web 4.x, tokio, and serde dependencies.
   Set edition to 2021.

.. spec:: Main entry point with Actix HttpServer
   :id: SPEC_002
   :status: approved
   :specified_by: REQ_002

   ``src/main.rs`` creates an ``HttpServer`` bound to ``127.0.0.1:8080``
   with a single ``App`` containing the index route.

Group 2: Home Page
------------------

.. spec:: Index route handler returning HTML
   :id: SPEC_003
   :status: approved
   :specified_by: REQ_001, REQ_004

   ``GET /`` handler returns ``HttpResponse::Ok()`` with content type
   ``text/html`` and an HTML body containing the AgentClinic branding.

.. spec:: Strict compiler configuration
   :id: SPEC_004
   :status: approved
   :specified_by: REQ_003

   Add ``#![deny(warnings)]`` to ``src/main.rs`` or configure via
   ``Cargo.toml`` / ``.cargo/config.toml`` to ensure zero-warning builds.
