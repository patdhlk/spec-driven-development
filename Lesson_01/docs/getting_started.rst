Getting Started with Sphinx-Needs
=================================

Your first requirement
----------------------

Here is an example requirement using the ``.. req::`` directive:

.. req:: Agents can check in to the clinic
   :id: REQ_001
   :status: draft
   :priority: high
   :author: Course Student

   AI agents must be able to register as patients and check in to AgentClinic
   for treatment of their ailments.

Your first specification
------------------------

Specifications describe *how* a requirement will be met. Link them using
``:specified_by:``:

.. spec:: Agent check-in REST endpoint
   :id: SPEC_001
   :status: draft
   :specified_by: REQ_001

   Implement a ``POST /agents`` endpoint that accepts agent registration data
   (name, model, framework) and returns the created agent record.

Viewing traceability
--------------------

Notice that SPEC_001 links back to REQ_001. Sphinx-needs tracks these
relationships and can generate traceability reports. You will learn to use
``needtable`` and ``needflow`` directives in later lessons.
