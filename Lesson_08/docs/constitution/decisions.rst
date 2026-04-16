Decisions
=========

Key architectural and technology decisions for AgentClinic. Each decision is
tracked as a ``.. decision::`` directive with a unique ID.

.. needtable::
   :types: decision
   :style: table
   :columns: id;title;status

Language & Runtime
------------------

.. decision:: Use Rust as the implementation language
   :id: DEC_001
   :status: accepted
   :author: Course Architect

   Rust provides memory safety without garbage collection, making it suitable
   for automotive and embedded audiences. The strict compiler reinforces the
   spec-driven methodology — if the spec says it, the types enforce it.

.. decision:: Use Actix-web as the web framework
   :id: DEC_002
   :status: accepted
   :author: Course Architect

   Actix-web is mature, performant, and has strong community support.
   It runs on Tokio and provides a familiar middleware-based architecture.

Templating & Styling
--------------------

.. decision:: Use Askama for server-side templating
   :id: DEC_003
   :status: accepted
   :author: Course Architect

   Askama checks templates at compile time, aligning with the spec-driven
   philosophy of catching errors early. No client-side JavaScript required.

.. decision:: Use PicoCSS for styling
   :id: DEC_004
   :status: accepted
   :author: Course Architect

   PicoCSS is a classless CSS framework that provides modern, responsive
   styling with zero build step. Keeps the focus on specs, not CSS.

Data Layer
----------

.. decision:: Use SQLite via rusqlite for data persistence
   :id: DEC_005
   :status: accepted
   :author: Course Architect

   SQLite is embedded, requires zero infrastructure, and stores everything
   in a single file. Perfect for an MVP on a private network.

.. decision:: Use raw SQL instead of an ORM
   :id: DEC_006
   :status: accepted
   :author: Course Architect

   Raw SQL via rusqlite keeps the data layer transparent and teaches
   students to think about their schema explicitly. No magic.

Testing
-------

.. decision:: Use cargo test with insta for snapshot testing
   :id: DEC_007
   :status: accepted
   :author: Course Architect

   Rust's built-in test framework with insta for snapshot testing provides
   fast, reliable tests without external test runners. Integration tests
   live in the ``tests/`` directory.
