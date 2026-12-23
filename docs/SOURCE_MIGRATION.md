# Source migration notes

This repository was rebuilt from the two user-supplied legacy projects as a single portfolio demonstration. It is a new Rust implementation, not a line-by-line PHP port.

## Concepts retained

### Legacy SAW recruitment project

The SAW project supplied the recruitment framing and the concepts of:

- alternatives representing applicants;
- criteria with benefit/cost directions;
- per-criterion weights;
- a decision matrix;
- SAW normalization and weighted-sum ranking.

The original app also included recruitment periods, user roles, result persistence, PDF reporting, and applicant CRUD. Those operational features are outside this portfolio demo's scope.

### Legacy WP project

The WP project supplied the concepts of:

- alternative/criteria matrix;
- configurable numeric criteria weights;
- benefit/cost criteria;
- normalized weights;
- positive/negative exponents;
- weighted-product scores and normalized preference values. The legacy page rounded normalized exponents for display/calculation; the rebuilt version keeps full floating-point precision.

The old application used a tutoring-provider selection scenario. That dataset and scenario are not reused; the new project uses one synthetic recruitment scenario for both methods.

## Rebuilt from scratch

- Rust domain structs and validation;
- independent SAW and WP algorithm modules;
- stable log-domain WP preference calculation;
- Axum request handling;
- Askama HTML rendering;
- custom responsive CSS;
- automated Rust tests;
- GitHub Actions checks;
- algorithm and research documentation.

## Legacy defects not carried forward

- SQL statements assembled directly from request values;
- GET links that performed deletion;
- weak or plaintext password storage in the legacy apps;
- missing validation for numeric criteria/weights;
- result ordering that did not consistently match calculated preference values;
- hard-coded local database credentials.

## Deliberately excluded

- PHP, MySQL/MariaDB, WordPress, Composer, Bootstrap, Bulma, jQuery, and the legacy UI;
- old administrator accounts, plaintext passwords, database settings, or connection credentials;
- original company branding and the former recruitment-company name;
- original tutoring-company/course-provider names;
- applicant personal information and stored evaluation records;
- automated acceptance/rejection decisions.

## New example model

The project uses fictional candidates and four criteria: technical assessment, relevant experience, communication, and expected salary. These are teaching inputs, not validated recruitment criteria or a recommendation for a real employer.
