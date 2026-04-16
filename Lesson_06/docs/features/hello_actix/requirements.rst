Hello Actix — Requirements
==========================

Requirements for :need:`FEAT_001` (Hello Actix).

.. req:: Single route returns HTML
   :id: REQ_001
   :status: open
   :priority: high
   :requires: FEAT_001

   The application must serve a single ``GET /`` route that returns an HTML
   page with the AgentClinic name and a welcome message.

.. req:: Server binds to configurable port
   :id: REQ_002
   :status: open
   :priority: medium
   :requires: FEAT_001

   The server must bind to ``127.0.0.1:8080`` by default. The port should
   be easy to change in the source code.

.. req:: Strict TypeScript-equivalent compiler settings
   :id: REQ_003
   :status: open
   :priority: high
   :requires: FEAT_001

   The Rust project must compile with no warnings. Use ``#![deny(warnings)]``
   or equivalent Clippy configuration to enforce strict compilation.

.. req:: Placeholder home page with clinic branding
   :id: REQ_004
   :status: open
   :priority: medium
   :requires: FEAT_001

   The home page must include the AgentClinic name, a tagline, and a
   placeholder message indicating the clinic is open for business.
