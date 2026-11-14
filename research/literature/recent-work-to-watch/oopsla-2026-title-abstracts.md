# OOPSLA 2026: titles and abstracts

Captured 2026-11-14 from the official conference program.

Source: [https://2026.splashcon.org/track/oopsla-2026](https://2026.splashcon.org/track/oopsla-2026)

Entries are OOPSLA research-paper program records with a publication DOI and abstract.
Entries: 131.

## (Dis)Proving Spectre Security with Speculation-Passing Style

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/23/-Dis-Proving-Spectre-Security-with-Speculation-Passing-Style)
DOI: [10.1145/3798222](https://doi.org/10.1145/3798222)

Constant-time (CT) verification tools are commonly used for detecting potential side-channel vulnerabilities

in cryptographic libraries. Recently, a new class of tools, called speculative constant-time (SCT) tools, has

also been used for detecting potential Spectre vulnerabilities. In many cases, these SCT tools have emerged

as liftings of CT tools. However, these liftings are seldom defined precisely and are almost never analyzed

formally. The goal of this paper is to address this gap, by developing formal foundations for these liftings, and

to demonstrate that these foundations can yield practical benefits.

Concretely, we introduce a program transformation, coined Speculation-Passing Style (SPS), for reducing

SCT verification to CT verification. Essentially, the transformation instruments the program with a new input

that corresponds to attacker-controlled predictions and modifies the program to follow them. This approach

is sound and complete, in the sense that a program is SCT if and only if its SPS transform is CT. Thus, we can

leverage existing CT verification tools to prove SCT; we illustrate this by combining SPS with three standard

methodologies for CT verification, namely reducing it to noninterference, assertion safety, and dynamic taint

analysis. We realize these combinations with three existing tools, EasyCrypt, Binsec/Rel, and CTGrind, and

we evaluate them on Kocher’s benchmarks for Spectre-v1. Our results focus on Spectre-v1 in the standard CT

leakage model; however, we also discuss applications of our method to other variants of Spectre and other

leakage models.

DOI

Santiago Arranz OlmosMPI-SPGermany

## A Design Space Exploration of Async/Await

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/145/A-Design-Space-Exploration-of-Async-Await)
DOI: [10.1145/3839519](https://doi.org/10.1145/3839519)

Many modern programming languages include some form of asynchronous programming. In particular, a growing number now have what we call straight-line asynchrony: attempts to provide asynchronous functions that look similar to synchronous functions, thereby enabling asynchrony without introducing complex control. These languages often share construct names like async and await, which suggests that they have deep semantic similarities. Yet, a close examination reveals that these languages are quite different along several dimensions, often subtly. These differences have real semantic consequences: similar-looking programs can exhibit divergent behavior, confusing developers and language designers alike.

This paper therefore presents a design space exploration of straight-line asynchrony. We dissect several existing languages, and show how no two of them agree as a whole on design decisions that affect the presence and ordering of execution. We articulate a design space with nine dimensions covering the full lifecycle of an asynchronous computation, covering questions such as: What precise guarantees does a language give upon calling an asynchronous function? What happens at the end of a task’s life? How can a task handle being cancelled? We explore these questions through concrete examples, informal design discussion, and a formal semantics. Our ultimate goal is to help programmers, language designers, and language theorists all better understand the emerging landscape of straight-line asynchrony.

DOI Pre-print

Gavin GrayBrown UniversityUnited States

## A Language Approach to Fine-Grained Microarchitectural Observation

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/112/A-Language-Approach-to-Fine-Grained-Microarchitectural-Observation)
DOI: [10.1145/3839486](https://doi.org/10.1145/3839486)

Analyzing, understanding, and validating the performance of modern processors present significant challenges. These stem from two primary issues. First, it is difficult to construct “performance tests” that can test precisely scoped hypotheses about microarchitectural behavior. Second, it is difficult to make sense of performance measurements: hardware teams see too many low-level events that they struggle to map back to the tested programs, and software developers and security researchers can only observe coarse-grained performance counters. This paper addresses both challenges with a unified programming language approach that we prototype in a framework named HT.

To overcome the test-construction problem, our insight is that a broad range of microarchitectural effects are triggered by a specific software address layout. We introduce a DSL that enables specifying desired microarchitectural effects of a program through specifying its address layout, separately from its functional behavior. This separation is achieved using an SMT solver to compute a suitable instruction and data layout.

To overcome the observability challenge, we systematically link high-level software patterns down to raw hardware simulation outputs. We introduce flexible event-tracing constructs designed to construct custom, multi-cycle higher-level events from (single-cycle) low-level event logs, effectively acting as the bridge that connects software execution patterns to low-level hardware events.

We demonstrate HT’s utility on XiangShan, a production-grade open-source RISC-V processor, through three case studies: analyzing the performance impact of the Zicond RISC-V extension, reproducing subtle microarchitectural attacks, and characterizing the branch prediction behavior of Lua, an interpreted language.

DOI

Guokai ChenEPFLSwitzerland

## A Minimalist Proof Language for Neural Theorem Proving over Isabelle/HOL

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/73/A-Minimalist-Proof-Language-for-Neural-Theorem-Proving-over-Isabelle-HOL)
DOI: [10.1145/3798275](https://doi.org/10.1145/3798275)

Neural Theorem Proving (NTP) employs Large Language Models (LLMs) to automate formal proofs in proof assistants.

While LLMs have achieved relatively remarkable success in informal reasoning tasks using natural languages, the transition to mechanized formal theorem proving presents persistent challenges.

Mechanized proof languages often contain many syntactic constructs and diverse, specialized proof tactics, which facilitate expert use but have no direct counterpart in informal mathematical proofs.

These prover-specific idioms represent an additional burden for LLM-based NTPs that might be otherwise successful in generating informal proofs.

Seeking to bridge this gap between formal proof construction and informal reasoning, in order to better facilitate NTP, this work approaches these challenges from a language design perspective.

We look at common reasoning patterns in informal proofs and in existing mechanized proofs, and design Minilang (formally named Isabelle/Minilang), a minimalist proof language that captures these reasoning patterns.

In contrast to proof languages (informal and formal) that often feature a large collection of operations with unclear semantic boundaries, Minilang is deliberately kept minimalist — its core design comprises only 10 proof operations, each with clear semantic distinctions.

We further develop a rule-based translator from Isabelle's proof language (Isar) to Minilang, translating ~340,000 existing Isabelle proofs with an ~85% success rate.

Using this translated corpus, we finetune two LLMs to compare machine learning performance on Minilang versus the original Isar language.

Experiments show Minilang benefits the two LLMs by improving the pass@1 success rate on the PISA benchmark by up to 20/29 percentage points in comparison to the Isar-based LLMs w/wo Sledgehammer.

The pass@1 rate reaches 69.1%, exceeding the prior work Baldur's pass@64 (65.7%); the pass@8 rate reaches 79.2%, exceeding the state-of-the-art on PISA (71.0%) achieved by Magnushammer.

DOI

Qiyuan XuNanyang Technological UniversitySingapore

## A Tale of 1001 LoC: Potential Runtime Error-Guided Specification Synthesis for Verifying Large-Scale Programs

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/68/A-Tale-of-1001-LoC-Potential-Runtime-Error-Guided-Specification-Synthesis-for-Verify)
DOI: [10.1145/3798268](https://doi.org/10.1145/3798268)

Fully automated verification of large-scale software and hardware systems is arguably the holy grail of formal methods. Large language models (LLMs) have recently demonstrated their potential for enhancing the degree of automation in formal verification by, e.g., generating formal specifications as essential to deductive verification, yet exhibit poor scalability due to long-context reasoning limitations and, more importantly, the difficulty of inferring complex, interprocedural specifications. This paper presents Preguss - a modular, fine-grained framework for automating the generation and refinement of formal specifications. Preguss synergizes between static analysis and deductive verification by steering two components in a divide-and-conquer fashion: (i) potential runtime error-guided construction and prioritization of verification units, and (ii) LLM-aided synthesis of interprocedural specifications at the unit level. We show that Preguss substantially outperforms state-of-the-art LLM-based approaches and, in particular, it enables highly automated RTE-freeness verification for real-world programs with over a thousand LoC, with a reduction of 80.6%~88.9% human verification effort.

DOI

Zhongyi WangZhejiang UniversityChina

## A Type System for Optimizing Dynamic IFC

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/82/A-Type-System-for-Optimizing-Dynamic-IFC)
DOI: [10.1145/3839456](https://doi.org/10.1145/3839456)

Dynamic information-flow control (IFC) enforces confidentiality policies at runtime by tagging values with security labels and blocking policy-violating outputs by terminating the running system. Pervasive label tracking and enforcement checks incur high runtime costs, which limits practical IFC deployment to performance-insensitive workloads. We present a novel alternative called MinIF, a type-directed program transformation that statically eliminates the overhead of dynamic IFC for existing systems.

The central contribution of MinIF is a flow-sensitive type system that tracks which sensitive inputs influence a value and whether the enforcement mechanism would accept operations on it, even though the enforced policy is unknown to the type system. Using the type system, MinIF statically predicts enforcement outcomes and removes redundant checks along with the label-tracking code that served them, and we prove that the optimized program preserves both the behavior and the enforcement decisions of the original. For IFC systems with introspection, the optimization is fully automatic, as the introspection queries already present in the program supply all the permission information MinIF needs, with no programmer annotations. Unresolved checks surface as warnings, and the absence of warnings gives developers a static guarantee against enforcement-induced system termination.

We evaluate MinIF on Python programs running on the WebTTC dynamic IFC platform. On benchmarks, MinIF eliminates between 13% and 99% of the enforcement overhead, and compute-intensive workloads that time out under enforcement now complete in milliseconds.

DOI

Daniel Galán PascualETH ZurichSwitzerland

## AADT: Abstract Abstract Data Types

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/149/AADT-Abstract-Abstract-Data-Types)
DOI: [10.1145/3839523](https://doi.org/10.1145/3839523)

Proving properties of programs that manipulate compound data structures requires both disjunctive reasoning (e.g., a pointer may target different arrays) and relational reasoning. Existing abstract interpreters struggle to combine both: non-relational designs support modular composition of abstract domains but lose relations, while assignment-based relational designs capture relations but hinder modularity and reuse. We introduce open lattices and abstract abstract datatypes (AADT), a new foundation for building precise and reusable abstract domains for structured values. Open lattices generalize classical lattices by introducing shared symbolic values constrained by an abstract valuation domain, enabling relational reasoning across independently defined abstractions. AADTs are compositional transformers over open lattices that mirror the structure of concrete data types: addresses, records, unions, variants, arrays, and their arbitrary nesting. Because each AADT closely follows the concrete datatype definition, abstract domain operations are modular and easy to reuse or extend. Most AADT transformers that we provide are exact: when the abstract valuation domain is exact, the resulting abstraction is a precise translation of the concrete semantics. This enables applications beyond static analysis, such as counter-example generation. We formalize open lattices and AADTs, present key instances, and implement them in a framework for the analysis of C and binary programs. Our experiments show precision gains over state-of-the-art abstract interpreters, while maintaining comparable analysis times.

DOI

Julien SimonnetUniversité Paris-Saclay - CEA LISTFrance

## Abductive Inference of Separation Logic Specifications with Isorecursive User-Defined Predicates and Magic Wands

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/114/Abductive-Inference-of-Separation-Logic-Specifications-with-Isorecursive-User-Defined)
DOI: [10.1145/3839488](https://doi.org/10.1145/3839488)

Program verifiers based on separation logic, such as Gillian, VeriFast, and Viper, allow one to prove complex properties of heap-manipulating, concurrent programs. These tools automate a large part of the proof search, but require a substantial amount of annotations such as method pre- and postconditions and loop invariants. Inference techniques such as bi-abduction can alleviate this burden, but existing techniques are too restrictive to be used in expressive program verifiers. In particular, existing bi-abduction techniques do not support the magic wand connective, so that inference for iterative traversals of structures beyond list segments is limited. Moreover, they rely on an equirecursive interpretation of predicates, instead of the isorecursive interpretation used by most SMT-based verifiers.

In this paper, we present a novel abductive inference that addresses these limitations. It infers loop invariants that combine user-defined predicates with magic wands to keep track of the part of a data structure still to be traversed and the remainder of the data structure, such that ownership of the entire structure is retained after the traversal. Moreover, our abduction technique is the first to infer the auxiliary operations required by verifiers to manipulate predicates and wands.

We implemented our inference in Viper; our evaluation shows that our approach can infer over 80% of the specifications required to verify memory safety of a diverse benchmark set.

DOI

Nicolas KloseETH ZurichSwitzerland

## Accurate Residues for Floating-Point Debugging

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/152/Accurate-Residues-for-Floating-Point-Debugging)
DOI: [10.1145/3839526](https://doi.org/10.1145/3839526)

Floating-point arithmetic is error-prone and unintuitive. Floating-point debuggers instrument programs to monitor floating-point arithmetic at run time and flag numerical issues. To do so, they estimate residues—the difference between actual floating-point and ideal real values—for every floating-point value in the program. A large literature has explored various approaches for computing these residues accurately (leading to few false reports, i.e., false positives and false negatives) and efficiently (leading to low overhead over uninstrumented execution). Unfortunately, the most efficient methods, based on "error-free transformations", have a high rate of false positives, while the most accurate methods, based on high-precision arithmetic, are very slow. This paper builds on error-free-transformations-based approaches and aims to improve their accuracy while preserving efficiency.

To more accurately compute residues, this paper divides residue computation into two steps—rounding error computation and residue function evaluation—and shows how to perform each step accurately via careful improvements to the current state of the art. We evaluate on 44 large scientific computing workloads, focusing on the 14 benchmarks where prior tools produce false reports: our approach eliminates false reports on 10 benchmarks and substantially reduces them on the remaining benchmarks.

Moreover, we find that more complex numerical issues, such as those found in numerical analysis textbooks, require additional care, because floating-point debuggers suffer from absorption, in which two different machine-precision residues cannot both be computed accurately in a single execution. To address absorption, this paper introduces residue override, which re-executes the program multiple times, computing different residues in different executions and assembling a final "patchwork" execution where all residues are accurately computed. We evaluate on 169 standard benchmarks drawn from numerical analysis papers and textbooks, requiring only 3.6 re-executions on average. Among 34 benchmarks with false reports in the initial run, residue override is triggered on 29 of them and reduces false reports on 25 of them, averaging 7.1 re-executions.

DOI

Yumeng HeUniversity of UtahUnited States

## Agent-Based Automated Remediation for Vulnerabilities in Maven Projects

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/121/Agent-Based-Automated-Remediation-for-Vulnerabilities-in-Maven-Projects)
DOI: [10.1145/3839495](https://doi.org/10.1145/3839495)

Remediating vulnerabilities in open-source software (OSS) dependencies is vital to maintaining software supply chain security. However, current automated approaches almost exclusively rely on dependency upgrades, which is limited by the nature of upgrades, i.e., the availability of secure versions, version pinning, and API incompatibilities. To address the limitation, this paper presents Remedius, an agent-based remediation framework for Maven projects that unifies dependency upgrading and patch porting within a holistic optimization workflow. Remedius dynamically clusters dependencies by usage, gathers project-specific evidence through autonomous LLM-driven agents, and formulates a cost-aware remediation optimization problem solved via Satisfiability Modulo Theory (SMT). The agents translate complex contextual factors—such as compatibility, reachability, and patch difficulty—into solver-ready constraints, enabling flexible and scalable decision-making beyond what static rules or LLM reasoning alone can achieve. By redefining optimization at the vulnerability level rather than the dependency level, Remedius maximizes vulnerability coverage while preserving build correctness and runtime compatibility. An evaluation of 301 real-world Maven projects demonstrates that Remedius outperforms state-of-the-art baselines, achieving the highest number of vulnerabilities fixed and the

fewest build or test failures. These results highlight a new direction for automated OSS remediation beyond upgrade-only solutions toward adaptive, agent-driven vulnerability management.

DOI

Lyuye ZhangNankai University; Nanyang Technological UniversityChina

## Augur: Predicting View Serializability Violations in Relational Data Store Applications

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/106/Augur-Predicting-View-Serializability-Violations-in-Relational-Data-Store-Applicatio)
DOI: [10.1145/3839480](https://doi.org/10.1145/3839480)

Relational data stores are widely used because they provide persistence, scalability, and fault tolerance with a simple interface. However, most data store applications configure the data store to use weak isolation for scalable performance, permitting sporadic unserializable executions that produce incorrect results or failures. Prior work uses dynamic predictive analysis to infer violations from execution traces, but existing techniques cannot handle relational (i.e., SQL) queries with complex predicates, and they predict executions that do not violate View Serializability, leading to false negatives and false positives.

This paper introduces Augur, the first dynamic predictive program analysis that (1) supports data store applications with complex relational queries and (2) reports only executions that violate View Serializability. The evaluation demonstrates that Augur finds feasible, unserializable executions in OLTP-Bench programs and in the widely used e-commerce application Spree.

DOI

Chujun GengOhio State UniversityUnited States

## Automated Debugging of Datalog Programs

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/142/Automated-Debugging-of-Datalog-Programs)
DOI: [10.1145/3839516](https://doi.org/10.1145/3839516)

Distinguished Paper

Datalog has become a widely adopted language in program analysis, security, and data-intensive systems. However, debugging Datalog programs remains fundamentally challenging due to their declarative semantics, lack of explicit control flow, and massive scale of derived facts. Existing approaches, such as inspecting proof trees, algorithmic debugging, or interactive debugging, all require developers to manually navigate through deeply recursive derivations, which quickly becomes infeasible for real-world programs.

In this paper, we take a step toward fully automated debugging of Datalog programs. Our key insight is to reinterpret Datalog execution through a statistical lens: instead of explaining individual facts, we analyze multiple facts collectively, treating derived facts as test cases and their proof trees as execution spectra. This abstraction enables us to adapt Spectrum-based Fault Localization (SBFL) to Datalog, bridging the paradigm gap between declarative logic programs and automated debugging techniques originally designed for imperative languages. To enable systematic evaluation, we construct, to the best of our knowledge, the first benchmark suite for Datalog debugging, comprising 96 real-world instances (37 unique faults) mined from the evolution history of the Doop framework. Each instance is annotated with ground-truth faulty rules and organized under a three-level fault taxonomy. Experimental results demonstrate that our approach effectively localizes faults without any user interaction. The best suspiciousness metric achieves 87.50% Hit@1 (i.e., top-1 hit rate) for faulty rule localization, while faulty predicate localization reaches 37.50%–53.12% Hit@1.

Link to publication DOI

Jiashen WeiNanjing UniversityChina

## Automatic Propagation of Profile Information through the Optimization Pipeline

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/47/Automatic-Propagation-of-Profile-Information-through-the-Optimization-Pipeline)
DOI: [10.1145/3798247](https://doi.org/10.1145/3798247)

Profile-guided optimization (PGO) is a well-established technique for improving program performance, being integrated into major compilers such as GCC, LLVM/Clang, and Microsoft Visual C++. PGO collects information about a program's execution and uses it to guide optimizations such as inlining, and code layout. However, these very transformations alter the program's control flow, rendering the collected profiles stale or inaccurate. To deal with this problem, this paper investigates how to reuse profile data after optimization without re-executing the program. We study two complementary strategies: prediction, which estimates likely hot code paths in the optimized program, and projection, which transfers profile information from the original control-flow graph to its transformed version. We evaluate several techniques for reconstructing profile data, including a large language model (LLM)–based approach using GPT-4o, and a lightweight method that compares opcode histograms of code regions recursively to identify structural similarities. Our results show that the histogram-based method is not only simpler but also consistently more accurate than both the LLM-based approach and prior prediction and projection techniques, including those implemented in LLVM and the BOLT binary optimizer.

DOI

Elisa FrohlichFederal University of Minas GeraisBrazil

## Automatically Generating ML Compiler Backends from Tensor Accelerator ISA Descriptions

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/83/Automatically-Generating-ML-Compiler-Backends-from-Tensor-Accelerator-ISA-Description)
DOI: [10.1145/3839457](https://doi.org/10.1145/3839457)

Machine learning (ML) compilers play a key role in enabling high-performance implementations of ML workloads. These compilers use existing CPU and GPU backends to generate device-specific code. In recent years, many tensor accelerators (or AI accelerators) have been designed to further accelerate these workloads, with commercial products like AWS Trainium publicly available. However, compared to commodity hardware, a majority of tensor accelerators do not have mature ML compiler backends with robust code generation support. Moreover, tensor accelerator designs are subject to fast iteration cycles, making it difficult to manually develop and maintain ML compiler backends. Therefore, to enable faster integration of novel tensor accelerator designs in ML infrastructure, we need to make the compiler backend construction process more agile.

In this paper, we introduce ACT, a compiler backend generator that automatically generates compiler backends for tensor accelerators, given just the instruction set architecture (ISA) descriptions. These backends are integrated with XLA, a production ML compiler. ACT uses a novel ISA-parameterized compilation algorithm to generate a compiler backend with an equality-saturation-based instruction selection phase and a constraint-programming-based memory allocation phase. We generated compiler backends for 6 accelerator platforms from industry (e.g., AWS Trainium, Intel AMX) and academia (e.g., Gemmini). We showed that these generated backends match or outperform commercial compiler backends and expert-written kernel libraries, while maintaining low compilation overheads. Notably, ACT-generated backend for AWS NKI ISA improved the code generation coverage for AWS Trainium by 2.3x compared with AWS’s production compiler, neuronx-cc.

ACT is part of a larger open-source ecosystem, built around our ISA description language TAIDL, that automatically generates essential software tools, such as test oracles and compiler backends, from ISA descriptions of tensor accelerators. Our tooling has been adopted by multiple academic and industry teams designing novel tensor accelerators. The ecosystem is available at https://github.com/act-compiler/act.

DOI Pre-print

Devansh JainUniversity of Illinois at Urbana-ChampaignUnited States

## BackSmith: A Systematic Approach to Testing Compiler Backends

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/155/BackSmith-A-Systematic-Approach-to-Testing-Compiler-Backends)
DOI: [10.1145/3839529](https://doi.org/10.1145/3839529)

Compiler backends are critical for translating high-level code into efficient machine instructions, yet they remain relatively underexplored in compiler testing. Effective backend testing requires programs that expose low-level backend behaviors, but such features are difficult to generate and are frequently eliminated by earlier optimization passes. As a result, existing testing approaches often fail to adequately exercise backend behaviors and are therefore less effective at uncovering backend defects.

We present BackSmith, a black-box approach for testing compiler backends across compilers and architectures. BackSmith generates code snippets with two complementary properties: backend-oriented features that directly stress backend mechanisms such as instruction selection and register allocation, and optimization-resistant features that preserve program diversity by resisting excessive middle-end canonicalization. To further increase coverage of rare but critical backend behaviors, BackSmith also generates code snippets whose compiled assembly rarely arises during random generation. It then integrates all three kinds of features into seed programs for backend testing.

We evaluated BackSmith on 16 mature GCC and LLVM backends. Over five months of testing, BackSmith uncovered 104 previously unknown backend bugs, 88 of which have been confirmed or fixed, demonstrating the effectiveness of our approach in systematically exposing backend defects.

DOI

Hongyu ChenNanjing UniversityChina

## Beacon: Detecting Broken Access Control Vulnerabilities in DBMSs via System Catalog Consistency Validation

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/34/Beacon-Detecting-Broken-Access-Control-Vulnerabilities-in-DBMSs-via-System-Catalog-C)
DOI: [10.1145/3798232](https://doi.org/10.1145/3798232)

Access control in DBMSs is critical for ensuring data security and integrity. However, the increasing complexity of its implementation often introduces broken access control (BAC) vulnerabilities. These vulnerabilities can lead to severe consequences, including privilege escalation, unauthorized data access, or even full compromise of the DBMS. Existing manual testing for BAC vulnerabilities is time-consuming and incomplete. Automated methods like static analysis also struggle in DBMSs, as static rules are difficult to apply to multi-level and dynamically changing privileges.

In this paper, we propose Beacon, which detects BAC vulnerabilities by validating the consistency between SQL operations and system catalogs. Our key insight is that the visibility of objects in the system catalogs is consistent with the user's access control: if an object is invisible to a user in the system catalogs, the user should not have any access privileges on that. Any inconsistency suggests that a user is exceeding their privileges, indicating a potential BAC vulnerability. We used Beacon to test eight popular DBMSs (e.g., MySQL and MariaDB), uncovering 39 previously unknown BAC vulnerabilities. Among them, 19 result in privilege escalation, and 20 lead to unauthorized information disclosure.Moreover, 7 of them have existed in DBMSs for more than 6 years, with the longest-persisting one lasting 13 years. DBMS vendors took these issues seriously and have already confirmed all of these vulnerabilities. Many vendors provided positive feedback, recognizing the importance of addressing these vulnerabilities. For instance, OceanBase awarded bounties for reported vulnerabilities, underscoring Beacon's role in improving DBMS access control.

DOI

Zongrui PengTsinghua UniversityChina

## Beer: Interactive Alarm Resolution in Bayesian Program Analysis via Exploration-Exploitation

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/15/Beer-Interactive-Alarm-Resolution-in-Bayesian-Program-Analysis-via-Exploration-Explo)
DOI: [10.1145/3798214](https://doi.org/10.1145/3798214)

Interactive Bayesian program analysis enhances static analysis by modeling derivations as probabilistic dependencies, enabling ranking alarms by calculated confidences, proposing highly likely alarms for user inspection, and updating confidences with inspection results. Existing interactive approaches adopt a purely greedy, exploitation-only selection strategy that always inspects the highest-confidence alarm. However, such strategies are prone to local optima, leading to redundant inspections and delayed identification of true alarms.

We propose \textsc{Beer} (Bayesian Exploration-Exploitation Ranker), a framework that systematically integrates the Exploration-Exploitation trade-off into Bayesian program analysis. \textsc{Beer} leverages structural correlations between alarms—derived from shared root causes in the Bayesian model—to estimate expected information gain and guide exploration. When repeated false alarms indicate model stagnation, \textsc{Beer} selects alarms from minimally explored, highly correlated clusters to accelerate learning.

Implemented atop the \textsc{Bingo} framework, \textsc{Beer} achieves up to 32% effectiveness in ranking efficiency over the greedy baseline on datarace, thread-escape, and taint analyses, demonstrating the efficacy of exploration-guided alarm resolution.

DOI

Haoran LinPeking UniversityChina

## Beyond Nominality: Faster Rapid Type Analysis in the Presence of Structural Subtyping

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/81/Beyond-Nominality-Faster-Rapid-Type-Analysis-in-the-Presence-of-Structural-Subtyping)
DOI: [10.1145/3839455](https://doi.org/10.1145/3839455)

Rapid Type Analysis (RTA) is an important algorithm used in constructing whole-program call graphs. RTA occupies a special middle ground between precision and speed, making it an algorithm of choice for many industry-scale downstream program analysis tasks. RTA’s core subtyping query, which asks whether a concrete type 𝐶 implements an interface 𝐼, is cheap under nominal subtyping: the implements relation is syntactically expressed and hence resolved in constant time.

Under structural subtyping, however, the hierarchy is implicit and must be computed by comparing method sets. RTA discovers types incrementally during its fixed-point iteration, and the naive approach checks each newly discovered concrete type (interface type) against all known interface types (concrete types) so far. The resulting analysis performs a number of “implements” calls equal to the product of the total number of concrete (|𝐶|) and interface (|𝐼|) types (𝑂(|𝐶|×|𝐼|)). For large programs in languages with structural subtyping, such as Go, the RTA algorithm is less effective at rapidly finding these relationships, slowing call graph construction.

We present Kumo, an improvement to the RTA algorithm that addresses its weaknesses in structurally

typed languages. With Kumo, we solve the aforementioned problem with two techniques: first, we reduce

the work overhead of discovering subtypes using a purpose-built method index technique, and second,

we efficiently parallelize the algorithm to achieve high speedups. The method index exploits a necessary condition of structural subtyping—matching types must share at least one method name—to restrict each implements check to a small set of plausible candidates, reducing the check count to near-linear in practice. The parallelization exploits the fixed-point iteration of RTA while guaranteeing correctness via a subtle event ordering; fine-grained synchronization ensures scalability.

We evaluate Kumo on an industrial corpus of 969 Go services at Uber. Relative to Go’s unmodified standard-library RTA, Kumo achieves a median speedup exceeding 116×with peaks reaching 268×, using 64 workers. Kumo is being used in Uber’s CI systems on every code diff, and the speedups translate to reducing the most expensive graph construction step from 40 minutes to under 15 seconds using 64 parallel workers on large programs. While evaluated on Go, the technique applies to any language with structural subtyping.

DOI

Elton PintoGeorgia Institute of TechnologyUnited States

## Block Tests

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/72/Block-Tests)
DOI: [10.1145/3798274](https://doi.org/10.1145/3798274)

Inline tests validate single program statements and were shown to find single-statement bugs or kill mutants that unit tests miss. Inline tests complement unit tests by enabling testing at a finer program granularity level than methods. So, inline tests can more easily find faults in target statements that unit tests do not reach, or where errors do not propagate to unit tests’ oracles. But, the limitation to single statements means inline tests cannot validate data or control flow across code fragments—sequences of multiple statements in a method.

We motivate the need for testing arbitrary fragments and propose block tests, which generalize inline tests and validate code fragments. To motivate, we discuss six software testing needs (e.g., due to increasing usage of lambdas in imperative code) for which unit tests are too coarse grained and inline tests are too fine grained. To bridge this gap, we propose syntax and semantics for specifying inputs, expected outputs, and scope of block tests. We also implement a block-test development kit (BDK) for writing and running block tests in Java.

We evaluate block tests and BDK in two ways. First, we write 1,012 block tests for 346 fragments in 146 open-source projects. Developer written unit tests do not cover 58.7% of these fragments, and automated unit-test generation does not reach 46% of them even after 30.8 CPU days. But, each block test takes us 2.2 minutes to write and 0.9 seconds to run on average. Second, we use mutation testing to evaluate the fault-finding effectiveness of block tests in fragments that unit tests cover. Block tests kill 4,418 of 9,554 mutants that survived unit tests. These results provide initial but strong evidence on block tests’ feasibility and utility. We outline an agenda for future research on block testing.

DOI

Kevin GuanCornell UniversityUnited States

## Bonsai: Efficient and Optimal Automatic Tensor Rematerialization for Memory-Constrained DNN Training

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/136/Bonsai-Efficient-and-Optimal-Automatic-Tensor-Rematerialization-for-Memory-Constrain)
DOI: [10.1145/3839510](https://doi.org/10.1145/3839510)

GPU memory is increasingly the primary bottleneck in scaling deep neural network (DNN) training, where the activation tensors footprint of a model may exceed the memory capacity. Tensor recomputation is a powerful technique that trades additional computation for reduced peak memory usage. However, existing approaches face a fundamental tension between performance optimality and computational scalability. On the one hand, solvers leverage Integer Linear Programming (ILP) to provide mathematically optimal solutions but suffer from the combinatorial explosion of the search space and thus become intractable for modern DNN models. On the other hand, heuristics-based approaches achieve scalability but sacrifice optimality altogether, resulting in suboptimal execution schedules.

The root cause of these inefficiencies in the state of the art is the mismatch in abstraction. This paper introduces Bonsai, a framework that tackles this scalability-granularity tension. At the heart of Bonsai is a novel abstraction of operator segmentation that breaks the computation graph into flexible, variable-sized units to enable a lightweight yet effective segment-based ILP formulation. By having segments, Bonsai collapses the search space and prunes redundant solutions that stall existing solvers. This abstraction enables Bonsai to maintain a holistic view of the entire model, ensuring that no optimization opportunity is lost while reducing the number of decision variables by orders of magnitude. The evaluation across a diverse set of DNN architectures and models demonstrates that Bonsai scales to real-world models, is up to 10.13$\times$ lower solver cost than state-of-the-art ILP solvers, and delivers up to 11% improvement in training throughput.

DOI

Dat NguyenTexas A&M UniversityUnited States

## Class-Dictionary Specialization with Rank-2 Polymorphic Functions

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/28/Class-Dictionary-Specialization-with-Rank-2-Polymorphic-Functions)
DOI: [10.1145/3798227](https://doi.org/10.1145/3798227)

Rank-2 polymorphism, when combined with type-class-constrained arguments, enables powerful abstractions and code reuse by allowing functions to accept arguments that are themselves ad-hoc polymorphic.

Optimizing compilers like the Glasgow Haskell Compiler (GHC) use techniques like class-dictionary specialization and inlining for optimization.

However, these techniques can falter when the rank-2 polymorphic functions are recursive.

Specializing the polymorphic arguments of recursive rank-2 polymorphic function applications requires inlining the applied function to expose type and dictionary applications to the arguments, but the compiler's heuristic-driven inliner is reluctant to inline recursive functions, risking non-termination during compilation.

This stalemate causes recursive rank-2 polymorphic functions to remain un-optimized and be left with a runtime penalty.

Within the Haskell ecosystem, we identify this stalemate within three widely used libraries: the Scrap Your Boilerplate (SYB) and SYB With Class (SYB3) generic-programming libraries, and a fragment of the \texttt{lens} optics library.

In these libraries, the combination of rank-2 polymorphism, type-class constraints and recursion is central to their implementation.

In this paper, we present a new optimization technique that breaks this stalemate and enables class-dictionary specialization with recursive rank-2 polymorphic functions.

We introduce a partial evaluator that strategically applies the standard transformations of inlining, $\beta$-reduction and memoization to applications of rank-2 polymorphic functions that are \emph{partially static}, i.e., whose arguments have some information known statically.

This process exposes applications of its polymorphic arguments onto concrete types and dictionaries, which can be specialized by the standard compiler optimization pipeline.

Additionally, we introduce type-constant folding to evaluate run-time type-equality tests statically, further leveraging static type information gained from partial evaluation.

We implement our technique as a GHC plugin and demonstrate its effectiveness by resolving the performance bottlenecks in the aforementioned Haskell libraries.

On SYB and SYB3 traversals, our technique achieves speedups of $43\times$ on average (up to $155\times$) and $6.1\times$ on average (up to $9.5\times$), respectively, matching the performance of their hand-written counterparts. On the fragment of the \texttt{lens} library containing the identified slowdowns, our technique achieves speedups of $1.6\times$ on average (up to $2.1\times$).

Link to publication DOI Pre-print

Yong Qi FooNational University of SingaporeSingapore

## Classifying Capabilities

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/100/Classifying-Capabilities)
DOI: [10.1145/3839474](https://doi.org/10.1145/3839474)

Capture checking in Scala 3 enables lightweight and practical effect and resource by recording capabilities in types. However, the system offers no way to reason about kinds of capabilities. Natural constraints such as “retaining only the control-flow capabilities of this closure” or “excluding all thread-local capabilities from this argument” become inexpressible. Both arise in the Scala~3 standard library: Try re-throws caught exceptions, so it retains only the control-flow capabilities of its body, and Future must not capture thread-local resources. The inability to state these constraints has kept parts of the library outside capture checking.

We introduce capability classifiers: a tree-structured, user-extensible hierarchy of tags that classify capabilities by their semantic role. Projections filter capture sets by classifier, supporting both inclusion (c.only[C]) and exclusion (c.except[C]). The tree structure enables decidable disjointness reasoning: classifiers on separate branches are guaranteed to be disjoint regardless of unknown extensions elsewhere in the hierarchy. We formalize classifiers as an extension of System Capless, a core calculus for capture checking, introducing a classifier kind algebra based on intersection, union, and subtraction of classifier subtrees. We extend the operational semantics to model exception interception and establish type safety, effect safety, and handler coverage via a big-step proof, fully mechanized in Lean 4. Classifiers are implemented in the Scala 3 capture checker, and we demonstrate their use on standard library types and real-world effect exclusion patterns.

DOI

Nguyen PhamEPFLSwitzerland

## CLower: Detecting Compiler Pessimization Bugs through Redundant Memory Accesses

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/50/CLower-Detecting-Compiler-Pessimization-Bugs-through-Redundant-Memory-Accesses)
DOI: [10.1145/3798250](https://doi.org/10.1145/3798250)

Compilers are expected to generate optimized code, but they sometimes introduce

pessimizations, quality-degrading redundant instructions. These bugs not only incur

performance overhead but also, critically, expand the attack surface by introducing

unexpected side effects (e.g., redundant memory accesses) without breaking compilation

correctness. Existing bug-finding methods are neither designed for nor effective

at identifying such security-sensitive pessimizations.

This paper presents CLower, a novel, black-box approach for automatically detecting

compiler pessimizations via redundant memory accesses.

CLower's core insight is that any extra global memory accesses in a fully optimized

binary, compared to the source, indicate a pessimization. To reliably distinguish

compiler-introduced redundancy from source-level redundancy, we generate random

C programs in which each global variable has a predetermined, controlled number of memory accesses.

CLower then executes the instrumented binary and verifies whether superfluous accesses

have been introduced during compilation.

We applied CLower to GCC and LLVM, reporting 23 unique bugs (21 in GCC, 2 in Clang),

with 16 confirmed as new pessimization bugs.

Our evaluation shows that CLower accurately detects diverse, impactful pessimization

bugs, the majority of which (75%) also manifest for heap-allocated objects,

demonstrating that the underlying compiler flaws are general and not limited to global memory.

Furthermore, we identify a systematic conflict between

compiler optimizations and pessimization bugs, which causes many such bugs to remain hidden

in compiler versions. This study sheds light on the under-explored area of compiler

pessimization and provides a practical tool for improving compiler quality.

DOI

Jianhao XuSoutheast UniversityChina

## Commit-Window Observation Contracts for Reactive Entity-Component Systems

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/93/Commit-Window-Observation-Contracts-for-Reactive-Entity-Component-Systems)
DOI: [10.1145/3839467](https://doi.org/10.1145/3839467)

Modern entity-component systems (ECS) runtimes expose structural events (\texttt{OnAdd}, \texttt{OnSet}, and \texttt{OnRemove}), change filters,

and continuous queries (CQ) so that systems rerun only where data changed;

yet the correctness of the underlying optimizations—coalescing notifications,

reordering write-disjoint updates within a commit window, caching CQ membership, iterating to quiescence—has lacked

a semantics that states the required \emph{commit-window observation contract}.

We present \emph{RxTCoreECS}, a calculus that formalizes this contract for reactive ECS

by integrating a Core-ECS store-and-scan baseline with a reactive transactional layer. Its key design point is an explicit two-tier notification model:

(i) an \emph{eventful} commit that emits a sequential per-operation trace, and

(ii) a \emph{net-effect} commit that emits a per-cell delta (at most one event per cell per commit window).

The target contract is intentionally windowed: observers are

order-insensitive within a commit window, and \texttt{Changed} is a dirty-by-write post-membership filter rather than a semantic-equality test.

We define a window-local observational equivalence, relative to the incoming queue prefix, that quotients event order only within one commit window, prove schedule independence under write-disjointness,

and connect the two layers by a

coalescing refinement and a forward simulation theorem.

We add a CQ-cache model with correctness lemmas for \texttt{Added/Removed/Changed} deltas, an explicit version/filter alignment theorem exposing the once-per-window bump policy for touched entities and cells, and a fuel-bounded

quiescence loop. We prove a

reusable all-dirty scan-closure schema under explicit round-refinement and stability obligations.

All formal definitions and named results in the paper are mechanized and checked in Rocq.

DOI

Tomoyuki AotaniShibaura Institute of TechnologyJapan

## Commuting Conversions and Join Points for Call-by-Push-Value

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/11/Commuting-Conversions-and-Join-Points-for-Call-by-Push-Value)
DOI: [10.1145/3798210](https://doi.org/10.1145/3798210)

Distinguished Paper

Levy's call-by-push-value (CBPV) is a language that subsumes both call-by-name and call-by-value lambda calculi by syntactically distinguishing values from computations and explicitly specifying execution order. This low-level handling of computation suspension and resumption makes CBPV suitable as a compiler intermediate representation (IR), while its substitution evaluation semantics affords compositional reasoning about programs. In particular, $\beta\eta$-equivalences in CBPV have been used to justify compiler optimizations in low-level IRs. However, these equivalences do not validate \emph{commuting conversions}, which are key transformations in compiler passes such as A-normalization. Such transformations syntactically rearrange computations without affecting evaluation order, and can reveal new opportunities for inlining.

In this work, we identify the commuting conversions of CBPV, define a \emph{commuting conversion normal form} (CCNF) for CBPV, present a single-pass transformation into CCNF based on A-normalization, and prove that well-typed, translated programs evaluate to the same result. To avoid the usual code duplication issues that also arise with A-normal form, we adapt the explicit join point constructs by Maurer et al. Our results are all mechanized in Lean 4.

Link to publication DOI

Jonathan ChanUniversity of PennsylvaniaUnited States

## Compiling Quantum Regular Language States

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/84/Compiling-Quantum-Regular-Language-States)
DOI: [10.1145/3839458](https://doi.org/10.1145/3839458)

State preparation compilers for quantum computers typically sit at two extremes: general-purpose routines that treat the target as an opaque amplitude vector, and bespoke constructions for a handful of well-known state families. We ask whether a compiler can instead accept simple, structure-aware specifications while providing predictable resource guarantees. We answer this by designing and implementing a quantum state-preparation compiler for regular language states (RLS): uniform superpositions over bitstrings accepted by a regular description, and their complements. Users describe the target state via (i) a finite set of bitstrings, (ii) a regular expression, or (iii) a deterministic finite automaton (DFA), optionally with a complement flag. By translating the input to a DFA, minimizing it, and mapping it to an optimal matrix product state (MPS), the compiler obtains an intermediate representation (IR) that exposes and compresses hidden structure. The efficient DFA representation and minimization offloads expensive linear algebra computation in exchange of simpler automata manipulations. The combination of the regular-language frontend and this IR gives concise specifications not only for RLS but also for their complements that might otherwise require exponentially large state descriptions. This enables state preparation of an RLS or its complement with the same asymptotic resources and compile time, which to our knowledge is not supported by existing compilers. We outline two hardware-aware backends: SeqRLSP, which yields linear-depth, ancilla-free circuits for linear nearest-neighbor architectures via sequential generation, and TreeRLSP, which achieves logarithmic depth on all-to-all connectivity via a tree tensor network. On the theory side, we prove circuit-depth and gate-count bounds that scale with the system size and the maximal Schmidt rank of the target state, and we give compile-time bounds that expose the benefit of the initial DFA representation. We implement the full pipeline and evaluate it on Dicke and W states, random uniform superpositions, and complement states, comparing against general-purpose, sparse-state, and specialized baselines.

DOI

Armando BellanteMax Planck Institute of Quantum Optics; Munich Center for Quantum Science and TechnologyGermany

## Compiling WebAssembly Concolic Execution with Staging, Continuations, and Snapshots

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/124/Compiling-WebAssembly-Concolic-Execution-with-Staging-Continuations-and-Snapshots)
DOI: [10.1145/3839498](https://doi.org/10.1145/3839498)

Concolic execution is a variant of symbolic execution that runs a program simultaneously with concrete and symbolic inputs. It records the symbolic constraints encountered along a concrete execution path, then solves those constraints to generate inputs that explore new paths. Existing concolic engines generally follow one of two implementation strategies: Interpreter-based systems are comparatively simple to build but incur substantial interpretation overhead, while instrumentation-based systems avoid this overhead but typically re-execute the program from the beginning for each new input.

In this paper, we develop a new approach that achieves the best of both worlds. Starting from the concrete semantics of the target language, we first develop a definitional concolic interpreter and stage it to compile away interpretation overhead while retaining the simplicity of an interpretation-based implementation. By expressing the staged interpreter in continuation-passing style, we can capture execution snapshots at branch points and resume from them when exploring alternative paths, avoiding repeated execution from the program entry. Because snapshot-reuse can itself incur overhead, we further develop a heuristic that favors snapshot-reuse only when it is expected to be beneficial. We instantiate this approach for WebAssembly and implement it in a new concolic-execution compiler GenWasym. Across 184 benchmarks, GenWasym with staging along achieves a 29.4X average speedup over the interpreter-based WASP; heuristic snapshot-reuse further increases the speedup to 44.9X.

DOI Pre-print

Dinghong ZhongTufts UniversityUnited States

## Composing CRDTs Convergent by Construction

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/104/Composing-CRDTs-Convergent-by-Construction)
DOI: [10.1145/3839478](https://doi.org/10.1145/3839478)

Conflict-Free Replicated Data Types (CRDTs) are abstract data types that ensure eventual convergence among data replicas in distributed systems.

As they provide convergence out-of-the-box,

CRDTs have become key building blocks for highly available, collaborative,

and offline-capable systems, powering applications from real-time editors to distributed databases.

Adopting an individual CRDT is straightforward, but real-world software routinely requires composing them.

For example, an application might store a set of counters, combining a set CRDT with a counter CRDT.

Unfortunately, classical CRDT theory does not guarantee that a composition of convergent CRDTs converges,

forcing developers to reason about convergence again - the very burden CRDTs were introduced to remove.

In this paper, we introduce a compositional framework for a broad class of operation-based CRDTs.

It assembles CRDTs from five principal combinators –

Product, MapState, Associate, Traverse, and MapInterpretation –

each with built-in convergence guarantees.

Any CRDT assembled from these combinators is itself a CRDT, preserving convergence by construction.

This set is free of redundancy and subsumes previously proposed combinators.

We develop the framework, its underlying theory, and its proofs entirely in Lean 4,

producing a single artifact that serves as both the formal model and an executable, verified implementation.

Our reusable library, Crdtlib, provides implementations and proofs for every combinator and CRDT in this paper.

Our case studies

(i) implement common CRDTs from Shapiro et al.,

(ii) apply the combinators in a complete application, and

(iii) encode a JSON-structured tree CRDT as expressive as Automerge, with competitive runtime and memory use.

These case studies show that developers can compose CRDTs without re-proving convergence for each composite.

DOI Pre-print

Alexander Städing DominguezUniversity of St. GallenSwitzerland

## Debugging Debugging Information using Dynamic Call Trees

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/14/Debugging-Debugging-Information-using-Dynamic-Call-Trees)
DOI: [10.1145/3798213](https://doi.org/10.1145/3798213)

Debugging tools rely on compiler-generated metadata to present a source-language view, but current compilers often throw away or corrupt debugging information in optimised programs. Attempts to test debugging information are confounded by ad-hoc limitations of the debug info formats and a lack of clarity on whether the compiler or the format is to blame for any given loss. Adopting the "residual program" conceptual view of debug info, we conduct a study of the quality of debugging information in respect of the <i>source-level dynamic call trees</i> it can recover. We compare the trees recovered from optimised and unoptimised versions of the same program, producing a classification of the observed divergences. For each class, we analyse whether format or compiler is to blame and identify specific ways to address these defects. We also validate our classification across a larger collection of well-known codebases.

DOI Pre-print

J. Ryan StinnettKing's College LondonUnited Kingdom

## DeCo: A Core Calculus for Incremental Functional Programming with Generic Data Types

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/64/DeCo-A-Core-Calculus-for-Incremental-Functional-Programming-with-Generic-Data-Types)
DOI: [10.1145/3798264](https://doi.org/10.1145/3798264)

Incrementalization speeds up computations by avoiding unnecessary recomputations and by efficiently reusing previous results.

While domain-specific techniques achieve impressive speedups, e.g., in the context of database queries, they are difficult to generalize.

Meanwhile, general approaches offer little support for incrementalizing domain-specific operations.

In this work, we present DeCo, a novel core calculus for incremental functional programming with support for a wide range of user-defined data types.

Despite its generic nature, our approach statically incrementalizes domain-specific operations on user-defined data types.

It is, hence, more fine-grained than other generic techniques which resort to treating domain-specific operations as black boxes.

We mechanized our work in Lean and proved it sound, meaning incrementalized execution computes the same result as full reevaluation.

We also provide an executable implementation with case studies featuring examples from linear algebra, relational algebra, dictionaries, trees, and conflict-free replicated data types,

plus a brief performance evaluation on linear and relational algebra and on trees.

DOI Pre-print

Timon BöhlerTU DarmstadtGermany

## Decompiling for Constant-Time Analysis

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/2/Decompiling-for-Constant-Time-Analysis)
DOI: [10.1145/3798201](https://doi.org/10.1145/3798201)

The constant-time programming discipline is commonly used to protect cryptographic libraries against side-channel attacks. However, it is hard to write constant-time code; moreover, compilers can introduce constant-time violations. Therefore, it is important to ensure that assembly code is constant-time. One approach is to show that source programs are constant-time, and that constant-timeness is preserved by compilation. In this paper, we explore the methodological soundness and scalability of the Decompile-then-Analyze approach, a less conventional alternative that has been suggested in the broader setting of static analysis. Informally, the Decompile-then-Analyze approach uses decompilers a front-end for static analysis tools. As a motivation for our study, we show that current decompilers eliminate CT vulnerabilities before CT analysis, leading to non-CT programs being accepted as constant-time. Independently, we provide constructed examples of non-CT, exploitable, programs that are accepted by two popular CT analysis tools; in both cases the culprit are program transformations that are used internally prior to CT analysis and eliminate CT violations. While our examples do not invalidate the general approach of these tools, they emphasize the need for studying the Decompile-then-Analyze approach.

On the methodological side, we define the notion of CT transparency. Informally, a program transformation is CT transparent if does not eliminate nor introduce CT violations. We also provide general methods for proving that a transformation is CT transparent, and show that several transformations of interest are transparent. We also sketch an extension of CT transparency to speculative constant-time, which is used by cryptographic software as a protection against Spectre attacks.

On the practical side, we build a CT-transparent version of the popular LLVM-based decompiler RetDec, and combine it with CT-LLVM, an existing CT verification tool for LLVM. We evaluate the resulting tool, called CT-RetDec on a benchmark set of real-world vulnerabilities in binaries, and show that the modifications had significant impact on how well CT-RetDec performs.

DOI

Santiago Arranz OlmosMPI-SPGermany

## Designing GPU Data Structures for Efficient Memory Oversubscription

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/44/Designing-GPU-Data-Structures-for-Efficient-Memory-Oversubscription)
DOI: [10.1145/3798244](https://doi.org/10.1145/3798244)

Efficient concurrent data structures are important building blocks for accelerating applications on GPUs. With the ever-increasing memory footprint of GPU workloads, data structures used by kernels can exceed global memory capacity. Using the unified virtual memory (UVM) model is a popular approach for kernels to oversubscribe GPU memory without the need for explicit memory management by a programmer. However, we show that data structures executing with UVM can suffer from performance degradation due to the high overheads associated with data migration and thrashing for irregular access patterns.

In this paper, we propose two-level hierarchical designs for hash table and skip list data structures that aim to maximize access locality and handle use cases where the data structure oversubscribes GPU memory. The outer-level container enables efficient jumps to desired regions of the data structure, while the inner container allows operating on the data. The inner container is sized to facilitate efficient data transfers between the CPU and the GPU. Experimental results on a diverse set of input operation sequences show that our data structure designs substantially improve performance over optimized UVM baselines while supporting high degrees of GPU memory oversubscription. Importantly, our proposed design, when used to implement key-value stores in metagenomics classification and k-mer counting applications, achieves a geomean speedup of 2.06× for hash table and 2.37× for skip list over baseline UVM implementations.

DOI

Vipin PatelIIT KanpurIndia

## Detecting Flaky Tests by Controlling Nondeterministic API Behavior

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/65/Detecting-Flaky-Tests-by-Controlling-Nondeterministic-API-Behavior)
DOI: [10.1145/3798265](https://doi.org/10.1145/3798265)

Regression testing is an essential part of software development to ensure high-quality software; but the presence of flaky tests makes the testing outcomes unreliable. It is essential to proactively detect flaky tests, so developers are aware of them early on and can react appropriately in case they fail. While there has been prior work in detecting flaky tests, they either are developed to focus on specific flaky test types or can be imprecise in their analyses, such as by relying on AI models for prediction.

We present ChaosAPI, a framework to support detecting a variety of different types of flaky tests. Our insight is that the most effective approach to detecting flaky tests is to target the nondeterministic components that lead tests to have the flaky behavior in the first place. In particular, we target specific APIs within the Java Standard Library that all Java code relies on and that are known to exhibit nondeterministic behavior, such as those related to system time, concurrency, and environmental factors. During test execution, ChaosAPI modifies the behavior of these API calls, perturbing inputs and return values of these APIs in a systematic manner while still remaining compliant with the API specification. We can detect flaky tests by observing whether tests that previously passed would now fail when run through ChaosAPI.

Our evaluation on a prior dataset of known flaky tests, as well as running on test suites of other popular open-source projects, demonstrates that ChaosAPI not only detects more flaky tests than simple rerunning across a wide range of projects but also detects them more efficiently, making ChaosAPI a practical addition to the toolbox of flaky test detection techniques.

DOI

Hengchen YuanUniversity of Texas at AustinUnited States

## Differential Execution with Lexical Tracing

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/61/Differential-Execution-with-Lexical-Tracing)
DOI: [10.1145/3798261](https://doi.org/10.1145/3798261)

Incremental computing promises large speed-ups after small input edits. Yet, most incrementality approaches merely skip unchanged work and recompute the remaining sub-computations, even when the inputs change only slightly. Differential execution avoids this by propagating data changes (i.e., deltas), and prior work has shown how to develop a provably correct differential big-step semantics. Unfortunately, that semantics must still replay the original computation at every step, squandering much of the potential gain of incrementalization. While the semantics clearly needs caching to avoid recomputations, a sound and efficient caching discipline is challenging. First, each execution step must be uniquely identified; second, the identifier must remain stable even when the preceding control flow changes. To this end, we develop lexical tracing, which identifies execution steps through their path in the derivation tree of the big-step semantics. We then extend differential execution with lexical tracing and caching to deliver, for the first time, a formally verified, asymptotically efficient account of differential execution for imperative languages. In particular, we developed a novel mechanized theory of cache stability for lexical traces and their semantic rules, which was essential in proving the differential caching semantics correct and complete in Rocq.

DOI

Sebastian ErdwegKITGermany

## Direct Manipulation and Natural Language Programming, Together at Last?

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/113/Direct-Manipulation-and-Natural-Language-Programming-Together-at-Last-)
DOI: [10.1145/3839487](https://doi.org/10.1145/3839487)

<p>Decades of programming languages research has contributed novel approaches to program editing that go beyond modifying text, including direct manipulation programming, structure editing, and automated refactoring tools. However, the rapid growth of natural language programming largely reinforces a view of programs as text and program editing as (unstructured) text transformation. How can we develop unified programming systems that bridge the gap between these approaches, supporting multiple editing paradigms in concert? And how would such systems change the way we program? We take a first step toward answering these questions by introducing a framework that enables program editing via both direct manipulation and natural language, and instantiate this framework in a variant of the <code>cartokit</code> direct manipulation programming system (<code>cartokit</code><sub>DM+NL</sub>). Our key insight is to treat programs as sequences of <em>structured edits</em> and to use an <em>edit language</em> as a shared interface for both direct manipulation and natural language interactions, leveraging constrained decoding to support the latter. Using our instantiation, we conducted a within-subjects study (<i>N</i>=18) to understand how the <em>combination</em> of direct manipulation and natural language as editing modalities changes the programming process compared to each modality alone. Perhaps surprisingly, we found that study participants overwhelmingly chose to edit via direct manipulation when both modalities were available, performing just 6.14% of edits via natural language. Our thematic analysis of study sessions revealed that direct manipulation aided task decomposition, encouraged incremental editing, and helped mitigate known challenges in natural language programming related to understanding model capabilities and interpreting model-generated code. Conversely, natural language editing came into play largely to automate, parameterize, and replay known edits that would otherwise be repeated tediously by hand. Our edit-based framework and study findings lay out a possible pathway for future research on programming systems that blend natural language with alternative editing modalities, building on the foundation of edit languages.</p>

DOI Pre-print

Parker ZieglerUniversity of California at BerkeleyUnited States

## EditFlow: Benchmarking and Optimizing Code Edit Recommendation Systems via Reconstruction of Developer Flows

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/49/EditFlow-Benchmarking-and-Optimizing-Code-Edit-Recommendation-Systems-via-Reconstruc)
DOI: [10.1145/3798249](https://doi.org/10.1145/3798249)

Large language models (LLMs) for code editing have achieved remarkable progress, yet recent empirical studies reveal a fundamental disconnect between technical accuracy and developer productivity. Despite their strong benchmark performance, developers complete tasks 19% slower when using AI assistance, with over 68.81% of recommendations disrupting their mental flow. This misalignment stems from the use of static commit snapshots that lack temporal information, causing models to optimize for end results rather than the incremental, context-sensitive steps that align with developers’ natural reasoning process.

To bridge this gap, we present EditFlow, which benchmarks and optimizes subsequent code edit recommendation systems through the reconstruction of developer editing flows. EditFlow addresses three key challenges. First, collecting edit-order data that reflects developers’ flow is inherently difficult: manual annotation introduces prohibitive overhead, while development logs capture only single trajectories instead of all plausible editing flows. Second, benchmarking recommendation performance against developers’ ongoing editing flow requires a digital-twin-like simulation that can faithfully simulate the editing process. Third, existing heterogeneous systems vary drastically in scale and architecture, posing challenges for developing a unified optimization strategy that endows all models with mental-flow awareness regardless of design or capability.

To overcome these challenges, we propose three tightly coupled components: (1) a prompt auto-tuning mechanism that learns an optimized prompt for inferring the relative order between two edits, (2) a digital twin that replays reconstructed edit sequences to simulate developers’ editing process, and (3) EditFlow, a unified optimization strategy that optimizes the flow continuity of subsequent edit suggestions based on developers’ ongoing flow. Evaluations across diverse benchmarks, including manually annotated commits, real-world industrial code, and open-source repositories, show that EditFlow improves order reconstruction accuracy by 63.81%, reduces flow violations by over 75%, and boosts recommendation precision by 66.99%. A user study with 32 developers further demonstrates 25.11% faster task completion and significantly higher perceived recommendation quality. To the best of our knowledge, EditFlow is the first to evaluate and optimize code edit recommendation systems from the perspective of developers’ mental flow, establishing flow-awareness as a new dimension for advancing human-AI code collaboration.

DOI

Chenyan LiuShanghai Jiao Tong University; National University of SingaporeChina

## Effectively Propositional Higher-Order Functional Programming

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/59/Effectively-Propositional-Higher-Order-Functional-Programming)
DOI: [10.1145/3798259](https://doi.org/10.1145/3798259)

Decidable automation is a key feature of program verification tools, which makes them easier for non-expert developers to use and understand. Unfortunately, decidable fragments of logic are very restrictive, and not ideal for the expression of idiomatic programs. The decidable {\em Extended EPR} fragment, combined with an encoding technique called {\em relational abstraction}, has seen wide use for its ability to handle both quantifiers and uninterpreted functions. However, the complexity of the relational abstraction encoding, combined with its inherent incompleteness, still poses a significant obstacle to non-experts.

In this paper, we show that Extended EPR and relational abstraction can be deployed to achieve decidable, quantified verification within a familiar, principled domain: a higher-order, purely-functional programming language. We observe that, by defining the semantics of our language in terms of partial functions, we obtain a well-behaved, three-valued logic that matches the behavior of the relational abstraction encoding while hiding its complexity. We demonstrate that our prototype implementation can ergonomically replicate EPR-based program verification benchmarks and verify recursive programs on inductive datatypes.

DOI

Nicholas V. LewchenkoUniversity of Colorado BoulderUnited States

## Efficient Extraction for Effectful E-graphs

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/156/Efficient-Extraction-for-Effectful-E-graphs)
DOI: [10.1145/3839530](https://doi.org/10.1145/3839530)

E-Graphs have enabled recent advances in program optimization, synthesis, and verification, yet remain difficult to apply to effectful programs whose memory and I/O operations must respect execution order. Existing effect-aware extraction algorithms rely on integer linear programming (ILP) and dominate total runtime.

We introduce Statewalk DP, a new extraction algorithm that enforces effect ordering efficiently without external solvers. We prove that finding any effect-safe extraction is NP-complete, but show that Statewalk DP is tractable in statewalk width, a parameter that measures the complexity of dataflow interactions among effects. In practice, statewalk width generally remains small, enabling Statewalk DP to achieve order-of-magnitude speedups over ILP extraction while producing programs comparable to LLVM across our benchmarks. We implement the algorithm in EGGCC, a prototype e-graph-based compiler for imperative Bril programs, and demonstrate that effect-aware extraction is no longer a bottleneck.

DOI

Oliver FlattUniversity of WashingtonUnited States

## Equivalence Checking of ML GPU Kernels

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/96/Equivalence-Checking-of-ML-GPU-Kernels)
DOI: [10.1145/3839470](https://doi.org/10.1145/3839470)

With the rapid progress of deep learning and large language models (LLMs), companies spend enormous sums executing GPU kernels. These kernels have become prime targets for aggressive optimization. Recent efforts increasingly leverage LLMs to generate GPU kernels, but make no formal guarantees about the generated kernels. We present the first equivalence checker for GPU kernels and use it to formally verify the correctness of machine learning (ML) kernels optimized by hand, by LLM, and by compiler. We show that our equivalence checker is sound and, for a well-defined class of GPU kernels which includes many programs of interest, complete. Our implementation, VOLTA, can verify ML computations such as convolutions, matrix multiplications, and various attention mechanisms.

DOI

Benjamin DriscollStanford UniversityUnited States

## Experimental Evaluation Methodology for the Era of No Steady Performance

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/168/Experimental-Evaluation-Methodology-for-the-Era-of-No-Steady-Performance)
DOI: [10.1145/3839448](https://doi.org/10.1145/3839448)

Recent studies of virtual machine warm up have pointed out that even small deterministic microbenchmarks executed in tightly controlled circumstances often do not reach a steady state of peak performance. This impacts performance evaluation methodologies that focus on performance after warm up, because the lack of a steady state may violate common assumptions made when computing metrics such as the average performance or the confidence interval for that average.

Our work examines the reported lack of steady state in the context of comparatively larger virtual machine workloads. We document and analyze similar lack of steady state and argue that it should be considered an inherent property of these workloads rather than a fault. We introduce an updated performance evaluation methodology for workloads whose execution exhibits segments of steady state performance separated by sudden performance changes. Using the Renaissance benchmark suite for the Java Virtual Machine, we show that the methodology can produce confidence intervals that miss the true performance over 20 % less often than the existing methodologies.

DOI

Jaromír AntochCharles UniversityCzechia

## Fail Faster: Staging and Fast Randomness for High-Performance PBT

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/63/Fail-Faster-Staging-and-Fast-Randomness-for-High-Performance-PBT)
DOI: [10.1145/3798263](https://doi.org/10.1145/3798263)

Property-based testing (PBT) relies on generators for random test

cases, often constructed using embedded domain specific languages,

which provide expressive combinators for building and composing

generators. The effectiveness of PBT depends critically on the speed

of these generators.

%

However, careful measurements show that the generator performance of

widely used PBT libraries falls well short of what is possible,

due principally to (1) the abstraction overhead of their

combinator-heavy style and (2) suboptimal sources of randomness.

We characterize, quantify, and address these bottlenecks.

To eliminate abstraction overheads, we propose a technique based on

multi-stage programming, dubbed Allegro. We apply this technique to

leading generator libraries in OCaml and Scala 3, significantly

improving performance.

%

To quantify the performance impact of the randomness source, we carry

out a controlled experiment, replacing the randomness in the OCaml PBT

library with an optimized version.

%

Both interventions exactly preserve the semantics of generators,

enabling precise, pointwise comparisons.

%

Together, these improvements find bugs up to $13\times$ faster.

DOI

Cynthia RicheyUniversity of PennsylvaniaUnited States

## Filtr: Compiling Bioinformatics Recurrences

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/130/Filtr-Compiling-Bioinformatics-Recurrences)
DOI: [10.1145/3839504](https://doi.org/10.1145/3839504)

Many bioinformatics algorithms, such as sequence alignment and structure prediction, can be expressed as recurrence equations over a dynamic programming matrix. Efficient implementations of these algorithms for large-scale biological data often require changing the order in which matrix cells are calculated and pruning ineffectual regions of the matrix from consideration altogether, but these techniques typically complicate implementation. We introduce Filtr, a domain-specific language (DSL) and compiler framework for bioinformatics recurrences. Filtr keeps the core recurrence rules separate from the pruning and scheduling strategies, where pruning acts as an approximation to limit where in the DP matrix cells are computed, and scheduling determines the iteration order for how cells are explored. Filtr compiles these high-level descriptions into optimized C++ code that matches the performance of hand-tuned implementations while enabling rapid exploration of new heuristics. Filtr is competitive with hand-optimized sequence-alignment libraries, ranging from $0.95\times$ to $30\times$ faster across biological benchmarks.

DOI

Bala VinaithirthanStanford UniversityUnited States

## First-Class Refinement Types for Scala

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/167/First-Class-Refinement-Types-for-Scala)
DOI: [10.1145/3839541](https://doi.org/10.1145/3839541)

Refinement types—types qualified with logical predicates—have proven effective for lightweight verification in languages like Liquid Haskell, F*, and Dafny. However, in these systems refinements are either written in a separate specification language or treated as second-class annotations, disconnected from the host language's type system. This disconnect creates usability barriers: programmers must maintain two mental models, and refinements cannot interact with features like type inference, subtyping, or overloading.

We present the design of first-class refinement types for Scala 3, where refinements are ordinary types that participate in subtyping, inference, and pattern matching alongside existing language features. We prove type soundness of a core, pure calculus mechanized in Rocq, combining dependent function types, bounded polymorphism, positive equi-recursive types, union and intersection types, and refinement types, using a fuel-bounded definitional interpreter and semantic typing. A distinctive design choice is our partial-correctness semantics: predicates are arbitrary terms that may diverge, and type soundness requires no termination assumptions. Finally, we implement our design as a prototype extension of the Scala 3 compiler with a lightweight e-graph-based solver for predicate entailment.

Link to publication DOI

Matt BovelEPFLSwitzerland

## Floating-Point Usage on GitHub: A Large-Scale Study of Statically Typed Languages

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/4/Floating-Point-Usage-on-GitHub-A-Large-Scale-Study-of-Statically-Typed-Languages)
DOI: [10.1145/3798203](https://doi.org/10.1145/3798203)

Reasoning about floating-point arithmetic is notoriously hard. While static and dynamic analysis techniques or program repair have made significant progress, more work is still needed to make them relevant to real-world code. On the critical path to that goal is understanding what real-world floating-point code looks like.

To close that knowledge gap, this paper presents the first large-scale empirical study of floating-point arithmetic usage across public GitHub repositories. We focus on statically typed languages to allow our study to scale to millions of repositories. We follow state-of the art mining practices including random sampling and filtering based on only intrinsic properties to avoid bias, and identify floating-point usage by searching for keywords in the source code, and programming language constructs (e.g., loops) by parsing the code. Our evaluation supports the claim often made in papers that floating-point arithmetic is widely used. Comparing statistics such as size and usage of certain constructs and functions, we find that benchmarks used in literature to evaluate automated reasoning techniques for floating-point arithmetic are in certain aspects representative of 'real-world' code, but not in all.

We publish a dataset of 10 million real-world floating-point functions extracted from our study. We demonstrate in a case study how it may be used to identify new floating-point benchmarks and help future techniques for floating-point arithmetic to be designed and evaluated to match actual users' expectations.

DOI Pre-print

Andrea GilotUppsala UniversitySweden

## Formalizing the Linux eBPF Core ISA: A Mechanized Operational Semantics and Its Real-World Applications

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/75/Formalizing-the-Linux-eBPF-Core-ISA-A-Mechanized-Operational-Semantics-and-Its-Real-)
DOI: [10.1145/3839449](https://doi.org/10.1145/3839449)

This paper presents a mechanized formal semantics for the Linux eBPF instruction set architecture (ISA). We develop a small-step semantics in Rocq that faithfully formalizes all 153 sequential in-kernel instructions of the eBPF ISA. The semantics is fully executable and has been validated against the official Linux eBPF test suite. This extensive testing revealed inconsistencies in our original formalization. Using this semantics, we have designed, implemented, and verified the soundness of the bit-level abstract domain employed by the Linux eBPF verifier. Our semantics also complements the existing Linux eBPF documentation by providing a rigorous formal specification. During the formalization process, we have discovered previously unknown bugs in the Linux eBPF implementation, and developed new verifier optimizations; the corresponding kernel patches have been upstreamed.

DOI File Attached

Shenghao YuanZhejiang UniversityChina

## Frashokereti: Non-aborting Optimistically Replicated Objects

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/170/Frashokereti-Non-aborting-Optimistically-Replicated-Objects)
DOI: [10.1145/3798269](https://doi.org/10.1145/3798269)

Optimistic replication of objects avoids coordination and brings higher responsiveness and availability. However, when clients issue concurrent operations, conflicts naturally arise which can lead the replicated states to diverge or lose integrity. When conflicts occur, existing approaches resort to pessimism or abortion. This paper characterizes ORDTs (Optimistically Replicated Data Types), objects that can be optimistically replicated with convergence and integrity, and without aborting calls. It shows that ORDTs subsume CRDTs and transformed relational schema, and presents techniques to convert objects to ORDTs. It further proves that optimistic replication for objects that fall out of ORDTs is aborting and NP-Complete. Further, it presents an optimistic replication protocol for ORDTs called Frashokereti.It uses a statically decided order to efficiently order calls. The paper proves that Frashokereti is sound for every ORDT, i.e., Frashokereti is optimistic and non-aborting, and preserves convergence, integrity, and liveness properties. Experimental results show that Frashokereti significantly outperforms previous optimistic protocols.

DOI

Eric Man ChanUniversity of California at RiversideUnited States

## Fully-Automatic Type Inference for Borrows with Lifetimes

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/22/Fully-Automatic-Type-Inference-for-Borrows-with-Lifetimes)
DOI: [10.1145/3798221](https://doi.org/10.1145/3798221)

We present a new pure functional language and type system with borrows with lifetimes, and a corresponding fully-automatic type inference procedure. Inference provides users the performance benefits of borrows with lifetimes without requiring user annotation. If the user's program cannot be typed, inference inserts a handful of reference count operations so that it can be typed. We provide a heap semantics for our borrowing language and prove a soundness theorem, guaranteeing that well-typed programs do not violate memory safety. We implement our memory management strategy as part of the Morphic language stack and compare it to Perceus, a state-of-the-art reference-counting technique based on linear type inference. We find that our system is able to eliminate almost all reference count operations across a range of programs, reducing reference count increments by 75-100% on all benchmarks with reference count increments under the baseline. As a result, we achieve a 1.48x geomean speedup overall on all benchmarks.

DOI

William BrandonMassachusetts Institute of TechnologyUnited States

## Geo: A Query Rewrite Framework for Graph Pattern Mining

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/39/Geo-A-Query-Rewrite-Framework-for-Graph-Pattern-Mining)
DOI: [10.1145/3798239](https://doi.org/10.1145/3798239)

Graph pattern mining is important for analyzing graph data. Graph mining systems typically require answering pattern matching queries, which involve solving the NP-complete subgraph isomorphism problem. To address this, domain experts often develop custom pattern matching query optimization strategies based on exploiting substructural similarities across different patterns. While these optimizers can be effective, their development is challenging due to the complex structural properties of the patterns (e.g., subsymmetries), which are difficult to address. This complexity limits the exploration of interactions between different optimization strategies and restricts experts from continuously improving the optimizers—such as by incorporating additional custom or general pattern-based equivalences over time.

In this paper, we present a programmable pattern matching query optimizer called Geo, which automatically manages the interactions between various equivalences, ensures the optimizations maintain correctness of results, and simplifies the management of substructure equivalences. Geo exposes a simple but flexible language for expressing pattern equivalences as rewrite rules. By maintaining canonical representations of generated patterns during equality saturation, Geo avoids issues arising from syntactic differences in isomorphic patterns. Additionally, we develop embedded reconstructablility (EmRec) that tracks provenance across equivalences to ensure various reconstructability needs of desired outputs. Our evaluation demonstrates that Geo can discover novel query equivalences through complex composition of various rewrite rules, enabling our optimized queries to achieve a cost reduction of up to 99% compared to the queries in prior work. We further test Geo’s effectiveness at speeding up practical graph mining problems by using it in two representative case studies – approximate pattern matching and quasi-clique mining, and find it is highly effective at optimizing these tasks, enabling cost reductions of up to 71%.

DOI

Nazanin YousefianSimon Fraser UniversityCanada

## Grammar Repair with Examples and Tree Automata

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/42/Grammar-Repair-with-Examples-and-Tree-Automata)
DOI: [10.1145/3798242](https://doi.org/10.1145/3798242)

Context-free grammars (CFGs) are the de-facto formalism for declaratively describing concrete syntax for programming languages and generating parsers. One of the major challenges in defining a desired syntax is ruling out all possible ambiguities in the CFG productions that determine scoping rules as well as operator precedence and associativity. Practical tools for parser generation typically apply ad-hoc approaches for resolving such ambiguities, which might result in a parser's behaviour that contradicts the intents of the language designer. In this work, we present a user-friendly approach to soundly repair grammars with ambiguities, which is inspired by the programming by example line of research in automated program synthesis. At the heart of our approach is the interpretation of both the initial CFG and additional examples that define the desired restrictions in precedence and associativity, as tree automata (TAs). The technical novelties of our approach are (1) a new TA learning algorithm that constructs an automaton based on the original grammar and examples that encode the user's preferred ways of resolving ambiguities all in a single TA, and (2) an efficient algorithm for TA intersection that utilises reachability analysis and optimizations that significantly reduce the size of the resulting automaton, which results in idiomatic CFGs amenable to parser generators. We have proven the soundness of the algorithms, and implemented our approach in a tool called Greta, demonstrating its effectiveness on a series of case studies.

DOI

Yunjeong LeeNational University of SingaporeSingapore

## Granthi: Higher-Order Quantum Programming via Unitary Wiring

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/122/Granthi-Higher-Order-Quantum-Programming-via-Unitary-Wiring)
DOI: [10.1145/3839496](https://doi.org/10.1145/3839496)

Existing quantum programming languages confine higher-order structure to a classical host while restricting the quantum layer to first-order operations on qubits. This paper presents Granthi, a purely unitary higher-order quantum programming language built on three design commitments: quantum programs are first-class values that may be passed, returned, and coherently composed; additive structure is tag-preserving routing rather than observational branching, so control may remain in superposition; and programmer-facing finite label types with named reversible operations provide domain-level control spaces without exposing tag management.

Every well-typed term—including at function type—denotes a unitary on its boundary interface, and the compiler realizes exactly its wiring as a quantum circuit on the physical qubit layout (assuming correctness of the pytket backend).

Granthi is implemented end-to-end: an OCaml DSL elaborates surface programs through a binder-free core IR to executable quantum circuits via pytket. The language directly supports the quantum switch—the paper’s running example, compiled to a static circuit—as well as interference on control-flow history and structured finite control, all within the purely unitary fragment.

DOI

Samson AbramskyUniversity College LondonUnited Kingdom

## Handling Exceptions and Effects with Automatic Resource Analysis

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/8/Handling-Exceptions-and-Effects-with-Automatic-Resource-Analysis)
DOI: [10.1145/3798207](https://doi.org/10.1145/3798207)

There exist many techniques for automatically deriving parametric resource (or cost) bounds by analyzing the source code of a program. These techniques work effectively for a large class of programs and language features. However, non-local transfer of control as needed for exception or effect handlers has remained a challenge.

This paper presents the first automatic resource bound analysis that supports non-local control transfer between exceptions or effects and their handlers. The analysis is an extension of type-based automatic amortized resource analysis (AARA), which automates the potential method of amortized analysis. It is presented for a simple functional language with lists and linear potential functions. However, the ideas are directly applicable to richer settings and implemented for Standard ML and polynomial potential functions.

Apart from the new type system for exceptions and effects, a main contribution is a novel syntactic type- soundness theorem that establishes the correctness of the derived bounds with respect to a stack-based abstract machine. An experimental evaluation shows that the new analysis is capable of analyzing programs that cannot be analyzed by existing methods and that the efficiency overhead of supporting exception and effect handlers is low.

DOI

Ethan ChuCarnegie Mellon UniversityUnited States

## Heap Abstraction via Early-Confluent Object Merging for Pointer Analysis

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/111/Heap-Abstraction-via-Early-Confluent-Object-Merging-for-Pointer-Analysis)
DOI: [10.1145/3839485](https://doi.org/10.1145/3839485)

Heap abstraction critically affects both the efficiency and precision of pointer analysis for Java programs.

By merging heap objects allocated at different program points, heap abstractions can significantly improve analysis efficiency, but often at the cost of precision.

Mahjong, a state-of-the-art heap abstraction based on object merging, demonstrates that object merging can substantially improve the efficiency of pointer analysis while preserving precision for type-dependent clients; however, this client-specific guarantee limits its general applicability.

In this work, we investigate how to improve the efficiency of pointer analysis through object merging, while preserving precision in a manner independent of any particular client.

Our key insight is that, from the perspective of pointer analysis, many heap objects exhibit \emph{early flow confluence}: they are allocated at different program points and then quickly propagate to the same pointers (variables or fields), after which they continue to flow together through the program.

Merging such early-confluent objects has negligible impact on overall analysis precision.

In contrast, merging objects that do not flow to the same pointers, or that converge only much later, can introduce substantial precision loss.

Guided by this insight, we propose Valve, a new heap abstraction approach that efficiently identifies and merges early-confluent objects.

Valve encodes the flow information needed for early-confluence detection as nondeterministic finite automata (NFAs) and approximates mergeability checking via an NFA-equivalence test, enabling efficient object merging while retaining high precision.

We evaluate Valve on the largest benchmarks used in recent literature as well as modern large-scale Java applications, by integrating it with multiple state-of-the-art pointer-analysis techniques and directly comparing it with Mahjong. The results show that Valve achieves substantially higher precision than Mahjong for non-type-dependent clients, while maintaining comparable precision for type-dependent clients. At the same time, Valve delivers comparable or often better analysis efficiency across all evaluated cases.

Overall, Valve, as a heap abstraction approach, significantly improves the efficiency of pointer analysis across several state-of-the-art techniques while maintaining high precision (99.61% on average).

DOI Pre-print

Jinpeng WangNanjing UniversityChina

## Hermes: Making Path-Sensitive Pointer Analysis Scalable for Sparse Value-Flow Analysis

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/12/Hermes-Making-Path-Sensitive-Pointer-Analysis-Scalable-for-Sparse-Value-Flow-Analysi)
DOI: [10.1145/3798211](https://doi.org/10.1145/3798211)

Sparse Value-Flow Analysis (SVFA) is essential for detecting software bugs such as null pointer dereference and memory leak. However, SVFA heavily relies on path-sensitive pointer analysis, which faces significant scalability challenges when analyzing industrial-scale projects, notably the summary-explosion problem. To address this issue, we propose \textsc{Hermes}, which symbolizes memory side effects and constructs an incomplete Sparse Value-Flow Graph (SVFG) called Lazy Symbolic Expression Graph (LSEG). Leveraging this structure, \textsc{Hermes} builds inter-procedural value flows relevant to bug detection only when necessary, significantly reducing the overhead of pointer analysis and streamlining the bug-search paths. Evaluations on large-scale real-world projects demonstrate that, compared to the state-of-the-art, \textsc{Hermes} achieves average speedups of at least 9.84$\times$ and 4.79$\times$ for pointer analysis and bug search, respectively, without sacrificing the effectiveness of bug detection.

DOI

Yuxuan HeXiamen UniversityChina

## Hunting CUDA Bugs at Scale with cuFuzz

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/32/Hunting-CUDA-Bugs-at-Scale-with-cuFuzz)
DOI: [10.1145/3798231](https://doi.org/10.1145/3798231)

GPUs play an increasingly important role in modern software. However, the heterogeneous host-device execution model and expanding software stacks make GPU programs prone to memory-safety and concurrency bugs that evade static analysis. While fuzz-testing, combined with dynamic error checking tools, offers a plausible solution, it remains underutilized for GPUs. In this work, we identify three main obstacles limiting prior GPU fuzzing efforts: (1) kernel-level fuzzing leading to false positives, (2) lack of device-side coverage-guided feedback, and (3) incompatibility between coverage and sanitization tools. We present cuFuzz, the first CUDA-oriented fuzzer that makes GPU fuzzing practical by addressing these obstacles.

cuFuzz uses whole program fuzzing to avoid false positives from independently fuzzing device-side kernels. It leverages NVBit to instrument device-side instructions and merges the resultant coverage with compiler-based host coverage. Finally, cuFuzz decouples sanitization from coverage collection by executing host- and device-side sanitizers in separate processes. cuFuzz uncovers 43 previously unknown bugs (19 in commercial libraries) across 14 CUDA programs, including illegal memory accesses, uninitialized reads, and data races. cuFuzz achieves significantly more discovered edges and unique inputs compared to baseline approaches, especially on closed-source targets. Moreover, we quantify the execution time overheads of the different cuFuzz components and add persistent-mode support to improve the overall fuzzing throughput. Our results demonstrate that cuFuzz is an effective and deployable addition to the GPU testing toolbox. cuFuzz is publicly available at https://github.com/NVlabs/cuFuzz/.

Link to publication DOI Pre-print

Mohamed Tarek Ibn ZiadNVIDIAUnited States

## Hybrid Game Control Envelope Synthesis

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/31/Hybrid-Game-Control-Envelope-Synthesis)
DOI: [10.1145/3798230](https://doi.org/10.1145/3798230)

Control problems for embedded systems like cars and trains can be modeled by two-player hybrid games. Control envelopes, which are families of safe control solutions, correspond to nondeterministic policies that ensure a player following them will not lose. Each deterministic, finite specialization of the nondeterministic policy is a control solution. This paper synthesizes control envelopes for hybrid games that are as permissive as possible. It introduces subvalue maps, a compositional representation of such policies that enables verification and synthesis along the structure of the game. An inductive logical characterization in differential game logic (dGL) checks whether a subvalue map induces a sound control envelope which ensures that the player never loses, no matter what actions the opponent plays. The maximal subvalue map, which allows the most action options while still winning, is shown to exist and satisfy a logical characterization. An inductive subvalue map synthesis framework is obtained from the soundness characterization. An evaluation of the framework uses the significant expressivity of dGL to model and solve a broad range of control challenges.

DOI

Aditi KabraCarnegie Mellon UniversityUnited States

## Implementing Set-Theoretic Types

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/92/Implementing-Set-Theoretic-Types)
DOI: [10.1145/3839466](https://doi.org/10.1145/3839466)

Set-theoretic types provide a rich type algebra that supports unrestricted unions, intersections, and negations,

together with a decidable type constraint-solving algorithm known as tallying. These types are particularly well

suited for typing dynamic languages, where functions often exhibit both generic and overloaded behavior.

However, the complexity of their implementation has hindered their widespread adoption.

In this paper, we introduce a modular representation for set-theoretic types and revisit the algorithms for subtyping and tallying.

We compare our approach with the historical CDuce implementation and evaluate the performance impact of some optimizations

and design choices.

DOI File Attached

Mickaël LaurentCharles UniversityCzechia

## Incremental Program Synthesis from Event Logs

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/86/Incremental-Program-Synthesis-from-Event-Logs)
DOI: [10.1145/3839460](https://doi.org/10.1145/3839460)

The goal of program synthesis is to enable non-expert users to write programs by providing a specification instead of an implementation. To truly realize this goal, the specification must require no expertise and no effort to generate. We consider the problem of synthesizing automation scripts from only the logs that are automatically collected by many systems. Using our approach, users can automate tasks they usually perform manually, without having to know how to program them.

Because logs are collected automatically, the synthesis approach needs to scale to large sets of logs. We present a new algorithm to solve this task by incrementally extending an API-calling script with behavior exemplified by a sequence of log events, adding one sequence at a time. By minimizing the program modifications at each step, we preserve user intent and synthesize a program as general as possible. We show that our approach, implemented in a tool LogLoom, scales to synthesis tasks with more traces and more complex programs than existing techniques. LogLoom synthesizes scripts that are identical to reference solutions for 60 out of 72 benchmarks, compared to 14 for an existing symbolic approach and 39 for an LLM.

DOI

Jinwoo KimUniversity of California at San DiegoUnited States

## Infinitary Relational Logic

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/146/Infinitary-Relational-Logic)
DOI: [10.1145/3839520](https://doi.org/10.1145/3839520)

Relational program logics are a popular formalism for stating and proving properties that relate executions of several computations. We present Infinitary Relational Logic (IRL)—the first Hoare-style Separation Logic that allows one to state and prove relational properties of possibly infinite families of arbitrary programs. The key insights behind IRL are to (a) generalise relational program specifications in the style of Separation Logic triples to families of programs indexed by arbitrary infinite sets, and (b) provide general proof rules that support reasoning principles guided by the structure of these index sets.

We have implemented IRL as a foundational embedding and verification tool on top of the Lean proof assistant. We demonstrate its power by showcasing both the practical and theoretical advances IRL brings to the state of the art in deductive program verification. To show the former, we use IRL to specify and prove the correctness of a series of previously unverified algorithms from computer graphics and geo-spatial information systems that iterate over array-encoded continuous objects. In doing so, we show that specifying representations of implicitly continuous data using code rather than traditional state invariants offers pragmatic benefits in the form of concise and reusable proofs, while retaining full compatibility with conventional non-relational Hoare-style reasoning. To show the latter, we use IRL to specify and verify a novel notion we call Weird Machine Realisability, providing the first conceptual framework that formally characterises the space of unintended behaviours permitted by a vulnerable program. All our case studies are formalised in Lean.

DOI

Vladimir GladshteinNational University of SingaporeSingapore

## InspectCoder: Dynamic Analysis-Driven Self Repair through Interactive LLM-Debugger Collaboration

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/38/InspectCoder-Dynamic-Analysis-Driven-Self-Repair-through-Interactive-LLM-Debugger-Co)
DOI: [10.1145/3798238](https://doi.org/10.1145/3798238)

Complex logic errors in LLM-generated code are challenging to diagnose and repair.

While existing LLM-based self-repair approaches conduct intensive static semantic analysis or rely on superficial execution logs, they miss the in-depth runtime behaviors that often expose bug root causes—lacking the interactive dynamic analysis capabilities that make human debugging effective.

We present InspectCoder, the first agentic program repair system that empowers LLMs to actively conduct dynamic analysis via interactive debugger control. Our dual-agent framework enables strategic breakpoint placement, targeted state inspection, and incremental runtime experimentation within stateful debugger sessions. Unlike existing methods that follow fixed log collection procedures, InspectCoder adaptively inspects and perturbs relevant intermediate states at runtime, and leverages immediate process rewards from debugger feedback to guide multi-step reasoning, transforming LLM debugging paradigm from blind trial-and-error into systematic root cause diagnosis.

We conduct comprehensive experiments on two challenging self-repair benchmarks: BigCodeBench-R and LiveCodeBench-R. InspectCoder achieves 5.10%–60.37% relative improvements in repair accuracy over the strongest baseline, while delivering 1.67x-2.24x superior bug-fix efficiency respectively. We also contribute InspectWare, an open-source middleware that abstracts debugger complexities and maintains stateful debugging sessions across mainstream Python testing frameworks. Our work provides actionable insight into the interactive LLM-debugger systems, demonstrating the significant potential of LLM-driven dynamic analysis for automated software engineering.

DOI

Yunkun WangZhejiang UniversityChina

## Interactive Data Analysis with Lively Typed Tables

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/127/Interactive-Data-Analysis-with-Lively-Typed-Tables)
DOI: [10.1145/3839501](https://doi.org/10.1145/3839501)

Programming systems tailored for working with tabular data (\emph{tabular programming systems}), such as spreadsheets and computational notebooks, are essential tools in data science. However, widely adopted systems are limited by the absence of static typing, which restricts the editor support they can provide, particularly when code is organized into reusable functions. Statically typed alternatives are limited by the fact that many useful operations on tables produce results whose column schema is data-dependent, e.g. pivots, unstack operations, or one-hot encodings.

This paper introduces \emph{Hazel~Lab}, a new tabular programming system built as an extension of Hazel, a live gradually typed functional programming environment. It aims to combine the expressivity of dynamically typed systems with the editor support of static typing by incorporating several novel mechanisms into Hazel. Tables are manipulated as sequences of labeled tuples, and we add several useful gradually typed operations on labeled tuples to increase expressiveness, including operations that convert field names to and from strings. These operations support best-effort static typing and fall back to the unknown type when a schema cannot be statically determined. We evaluate the expressiveness of these core abstractions using the Brown Benchmark For Table Types (B2T2), finding that Hazel~Lab is able to reasonably express every example.

In order to improve type-based feedback, including error localization, when the fallback to the unknown type is needed, we introduce \emph{live typing}, which builds on the fact that Hazel is a maximally live programming environment, even when there are static errors in the code, to feed dynamically observed instantiations of statically unknown types back into the static type checker. This feedback is complementary to the dynamic feedback that Hazel already distinctively provides by way of its live probes. We introduce rich probes—an extension of live probes with domain-specific table views that allow users to edit their functional data pipelines through direct manipulation interactions.

We evaluate the usability of our overall design by conducting a lab study with 7 participants, asking them to perform a variety of data cleaning and analysis tasks. The study evaluates the usability and usefulness of the proposed features for users already familiar with statically typed functional programming, rather than to assess transfer to data science workflows by scientists without that training. We find that participants could effectively use the table operations for data cleaning and transformation tasks, and that live typing helped them both understand and debug existing analyses. Most participants responded positively to adopting the evaluated features in their own programming environments, with none responding negatively.

DOI Pre-print

Alexander BandukwalaUniversity of MichiganUnited States

## IRIDIUM: A Framework for Statically Optimizing JavaScript Programs

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/71/IRIDIUM-A-Framework-for-Statically-Optimizing-JavaScript-Programs)
DOI: [10.1145/3798273](https://doi.org/10.1145/3798273)

Static analysis of JavaScript remains notoriously difficult due to the language’s dynamically typed nature, unconventional scoping rules, and pervasive side effects. Unlike mature infrastructures such as LLVM for C/C++ or Soot for Java, comparable frameworks for JavaScript are fragmented and limited in scope. In this paper, we introduce IRIDIUM, a first-of-its-kind framework to statically optimize JavaScript programs. IRIDIUM systematically lowers JavaScript into a structured intermediate representation (called IRI) that models bindings, environments, and control flow explicitly. The resultant expressiveness enables more predictable analyses and transformations, ranging from dataflow tracking to optimization passes to executable code generation for existing runtimes, that are otherwise hindered by the language’s complexity. By bridging the gap between JavaScript’s surface syntax and the requirements of static analysis, IRIDIUM, thus, lays the foundation for a new generation of tools that can reason effectively about modern JavaScript applications.

DOI

Meetesh Kalpesh MehtaIIT BombayIndia

## LLM-Based Alarm Resolution Guided by Bayesian Program Analysis

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/162/LLM-Based-Alarm-Resolution-Guided-by-Bayesian-Program-Analysis)
DOI: [10.1145/3839536](https://doi.org/10.1145/3839536)

Abstract-interpretation-based static analyzers often report large numbers of alarms due to over-approximation. Although large language models (LLMs) can help filter alarms, per-alarm prompting is often inaccurate and expensive. LLMs often misjudge such end alarms, and the repeated context across queries wastes many tokens. We shift LLM judgment from end alarms to intermediate facts (e.g., alias or flow edges), which are easier to validate. If a fact is judged false, all dependent facts and alarms can be pruned. We capture these dependencies in a derivation graph, enabling analyzer-agnostic pruning for any tool that exposes derivations. Under a token budget, we define the fact impact prioritization problem, which asks which facts to query first to maximize expected downstream pruning. We solve it with Bayesian program analysis by estimating each fact’s pruning impact from rule probabilities and fact posteriors. Building on these ideas, we present an LLM-based alarm resolution framework guided by Bayesian program analysis. It iteratively queries high-impact facts that LLMs can judge accurately, prunes downstream nodes when a fact is false, and feeds the judgments back to the Bayesian model as high-confidence evidence. We evaluate our approach on a Java datarace analysis and a C taint analysis, showing that it improves alarm-resolution quality while substantially reducing token consumption compared with both unfiltered static analysis and per-alarm LLM judging.

DOI

Yifan ZhangPeking UniversityChina

## Mechanically Translating Iterative Dataflow Analysis to Algebraic Program Analysis

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/17/Mechanically-Translating-Iterative-Dataflow-Analysis-to-Algebraic-Program-Analysis)
DOI: [10.1145/3798216](https://doi.org/10.1145/3798216)

We propose a method for mechanically translating iterative dataflow analysis (IDA) algorithms to algebraic program analysis (APA) algorithms capable of computing exactly the same set of dataflow facts. The method is useful because while most of the dataflow analysis algorithms used in practice are expressed as iterative procedures, APA provides an alternative and inherently-compositional approach to solving dataflow problems, thus making it well suited for certain applications (e.g., incremental analysis of a program that goes through frequent code changes, or amortizing the cost of answering a large number of dataflow queries for the same program). However, manually crafting an APA algorithm not only is labor intensive and error prone but also can lead to suboptimal performance. Our method overcomes the limitation by providing a mechanical translation that guarantees to be correct by construction. Our method handles a broad class of dataflow analysis problems — the only requirements are that (1) the set of dataflow facts is finite and (2) the dataflow functions distribute over the confluence operation (e.g., set union). They include classical dataflow problems whose IDA algorithms can be expressed using Gen/Kill sets, such as reaching definitions, live variables, and available expressions. They also include non Gen/Kill problems such as copy constant propagation, truly-live variables, and possibly-initialized variables. Our experimental evaluation shows that the translated APA algorithms are not only simpler and easier to understand, but also significantly faster than manually-designed APA algorithms, especially for incremental program analysis.

DOI

Chenyu ZhouUniversity of Southern CaliforniaUnited States

## Metamorphic Testing for Infrastructure-as-Code Engines

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/27/Metamorphic-Testing-for-Infrastructure-as-Code-Engines)
DOI: [10.1145/3798226](https://doi.org/10.1145/3798226)

Infrastructure-as-Code (IaC) engines, such as Terraform, OpenTofu, and Pulumi, automate the provisioning and management of cloud resources. They parse IaC specifications and orchestrate the required actions, making them the backbone of modern clouds, and critical to the reliability of both the underlying infrastructure and the software that depends on it. Despite this importance, this class of systems has received little attention: prior work largely targets the correctness of IaC programs rather than the IaC engines themselves. Existing test suites rely on manually written oracles and struggle to expose faults that manifest across multiple executions, leaving a significant reliability gap.

We present EMIaC, a metamorphic testing framework for IaC engines. EMIaC defines metamorphic relations as graph-based transformations of IaC programs and checks invariants across executions of the original and transformed programs. A central novelty is our use of e-graphs in software testing, as both a test-input generator and an equivalence oracle. E-graphs compactly represent program equivalences, enabling the systematic generation of large spaces of equivalent IaC programs. To ground these relations, we analyze 43,593 real-world Terraform programs and show that IaC dependency graphs are typically small and sparse, making e-graphs a natural fit.

Evaluating EMIaC on Pulumi, Terraform, and OpenTofu, we show that it complements existing test suites by exercising engine-critical code paths and covering 98 previously untested statements in Terraform and 1,313 in Pulumi. EMIaC also uncovers previously unknown issues in all three test suites, improving their adequacy. Three test cases have been merged into Terraform's main branch, and Pulumi has merged a specification fix.

Link to publication DOI Pre-print

David SpielmannUniversity of St. GallenSwitzerland

## MetaSpace: Metamorphic Testing for Spatial Cognition in Embodied Agents

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/13/MetaSpace-Metamorphic-Testing-for-Spatial-Cognition-in-Embodied-Agents)
DOI: [10.1145/3798212](https://doi.org/10.1145/3798212)

An embodied agent is an intelligent entity that interacts with its environment through a physical body. Currently, the evaluation of embodied agents primarily relies on two paradigms: (1) manually annotated Visual Question Answering (VQA) pairs and (2) high-level task completion metrics, such as success in navigation or manipulation. The former is labor-intensive and subject to variability in annotation quality. The latter may obscure critical vulnerabilities, allowing agents to complete tasks through suboptimal means or safety violations, thereby concealing safety risks and inefficiencies. Given that spatial cognition is the cornerstone for executing embodied tasks, there is a pressing need to assess whether embodied agents possess robust spatial cognition during task execution.

Inspired by metamorphic testing principles in software engineering, we propose MetaSpace, a novel framework designed to evaluate the spatial cognition of agents. By leveraging spatiotemporal multimodal states derived from real execution trajectories, MetaSpace automatically generates test cases based on predefined metamorphic relations (MRs) grounded in logical rules and physical laws. Crucially, we encode these MRs as executable rules in a logic programming language (Prolog). Violations of these relations indicate failures in spatial cognition. Our empirical evaluation across three embodied scenarios demonstrates that MetaSpace successfully detects 90,422 spatial cognition errors in state-of-the-art (SOTA) MLLM-driven agents. We introduce the Spatial Cognition (SC) score to quantify performance. Results indicate that all SOTA agents achieve average scores between 0.44 and 0.52, significantly lower than the human benchmark of 0.96. Additionally, these agents struggle with directional tasks, with SC scores consistently below 0.38. In contrast, their performance in magnitude-related tasks is relatively better, with most SC scores exceeding 0.5. To mitigate the identified spatial cognition errors, we explore potential improvement strategies. Preliminary results suggest that traditional prompting techniques (e.g., Chain of Thought) are limited, while spatially-aware prompting (e.g., cognitive maps) shows promise. Our findings underscore the importance of ongoing community efforts to enhance embodied agent performance by prioritizing the improvement of spatial cognition, a fundamental requirement for executing embodied tasks.

DOI

Gengyang XuHong Kong University of Science and TechnologyChina

## MGQL: An Executable, Small-Step Semantics of GQL

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/85/MGQL-An-Executable-Small-Step-Semantics-of-GQL)
DOI: [10.1145/3839459](https://doi.org/10.1145/3839459)

Research and development of graph query languages has been gaining traction with the increase in popularity

of graph databases, specifically due to the flexible schema and other rich semantic offerings of the latter’s most

common underlying data model: the property graph. This has culminated in the standardization of the ISO

Graph Query Language (GQL) as ISO/IEC 39075 in 2024, the first international standard for property graph-

based graph query languages. However, ISO/IEC 39075 codifies its semantics informally across 600+ pages of

prose, making it difficult to formally reason about the standard or for a standard-faithful implementation.

Existing formalizations are not adequate because they either: (1) significantly reduce the semantic complexity

by omitting bag semantics, schemas, and composite queries on multiple graphs; (2) or significantly reduce the

syntactic complexity by only considering isolated fragments such as pattern-matching, leaving the full query

pipeline unformalized. Yet it is these semantic–syntactic features that make formalizing GQL non-trivial.

We present MGQL, the first mechanized, small-step operational semantics for a substantial read-only

fragment of GQL that is grounded in the ISO/IEC 39075 standard. Our formalization models multi-graph

property graphs with mixed edge directionality and supports a large fraction of GQL pattern constructs:

quantified paths and edges, directional and undirected matching, label expressions, pattern lists, and composite

queries. The semantics is supported by a schema-aware type system that refines variable types via closed-graph

schemas, tracks nullability, supports multiple composite query operators, and models quantified-path bindings

with list types. We prove that our type system is sound, ensuring an end-to-end guarantee of well-formed

queries yielding results that conform to their declared schemas. MGQL provides the first bridge between

GQL’s informal specification and a mechanized implementation, enabling formal reasoning about correctness.

DOI Pre-print

Aditya ThimmaiahUniversity of Texas at AustinUnited States

## Mixed Choice in Asynchronous Multiparty Session Types

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/56/Mixed-Choice-in-Asynchronous-Multiparty-Session-Types)
DOI: [10.1145/3798256](https://doi.org/10.1145/3798256)

We present a multiparty session type (MST) framework with \emph{asynchronous

mixed choice} (MC).

We propose a core construct for MC that allows transient inconsistencies in

protocol state between distributed participants, but ensures all participants

can always eventually reach a mutually consistent state.

We prove the correctness of our system by establishing a progress property and

an operational correspondence between global types and distributed local type

projections.

Based on our theory, we implement a practical toolchain for specifying and

validating asynchronous MST protocols featuring MC, and programming compliant

gen_statem processes in Erlang/OTP.

We test our framework by using our toolchain to specify and reimplement part of

the amqp_client of the RabbitMQ broker for Erlang.

DOI

Laura BocchiUniversity of KentUnited Kingdom

## Modular Type Safety for Traits with Extensible Variants and Deep Pattern Matching

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/140/Modular-Type-Safety-for-Traits-with-Extensible-Variants-and-Deep-Pattern-Matching)
DOI: [10.1145/3839514](https://doi.org/10.1145/3839514)

Traits provide a powerful mechanism for code reuse, as they allow the definition of shared behaviors that can be composed into classes. Scala traits in particular have been used extensively in both academia and industry to help define reusable components, especially in the context of domain-specific language (DSL) compilers. Pattern matching on the extensible data types representing a DSLs constructs plays a key role in these applications. However, guaranteeing static type safety in this context is challenging: in Scala, a program using traits may successfully type check but then throw a runtime exception due to non-exhaustive pattern matching. This paper proposes a novel trait language which, for the first time, combines several important features: extensible data types, deep pattern matching, method overriding, exhaustiveness guarantees, and separate type checking. The former three are crucial to supporting DSL analysis and optimization use cases, while the latter two are important for reliable and scalable software development in the large. We formalize our approach in the framework of Boolean-algebraic subtyping, but its core ideas could be adapted to other type systems; thanks to it, languages like Scala that feature traits and extensible variants can finally become type safe, improving the experience of developers working with DSL compilation and related use cases.

DOI

Andong FanUniversity of TorontoCanada

## noDice: Inference for Discrete Probabilistic Programs with Nondeterminism and Conditioning

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/16/noDice-Inference-for-Discrete-Probabilistic-Programs-with-Nondeterminism-and-Conditi)
DOI: [10.1145/3798215](https://doi.org/10.1145/3798215)

Probabilistic programming languages (PPLs) are an expressive and intuitive means of representing complex probability distributions. In that realm, languages like Dice target an important class of probabilistic programs: those whose probability distributions are discrete. Discrete distributions are common in many fields, including text analysis, network verification, artificial intelligence, and graph analysis. Another important feature in the world of probabilistic modeling are nondeterministic choices as found in Markov Decision Processes (MDPs) which play a major role in reinforcement learning. Modern PPLs usually lack support for nondeterminism. We address this gap with the introduction of noDice, which extends the discrete probabilistic inference engine Dice. noDice performs inference on loop-free programs by constructing an MDP so that the distributions modeled by the program correspond to schedulers in the MDP. Furthermore, decision diagrams are used as an intermediate step to exploit the program structure and drastically reduce the state space of the MDP.

DOI

Tobias GürtlerSaarland University; Saarland Informatics CampusGermany

## OBsmith: LLM-Powered JavaScript Obfuscator Testing

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/5/OBsmith-LLM-Powered-JavaScript-Obfuscator-Testing)
DOI: [10.1145/3798204](https://doi.org/10.1145/3798204)

JavaScript obfuscators are widely deployed to protect intellectual property and resist reverse engineering, yet their correctness has been largely overlooked compared to performance and resilience. Existing evaluations typically measure resistance to deobfuscation, leaving the critical question of whether obfuscators preserve program semantics unanswered. Incorrect transformations can silently alter functionality, compromise reliability, and erode security—undermining the very purpose of obfuscation. To address this gap, we present OBsmith, a novel framework to systematically test JavaScript obfuscators using large language models (LLMs). OBsmith leverages LLMs to generate program sketches—abstract templates capturing diverse language constructs, idioms, and corner cases—which are instantiated into executable programs and subjected to obfuscation under different configurations. Besides LLM-powered sketching, OBsmith also employs a second source: automatic extraction of skeletons from real programs. This extraction path enables more focused testing of project-specific features and lets developers inject domain knowledge into the resulting test cases. OBsmith uses two techniques to derive test oracles: (i) reference-oriented equivalence testing, which takes the original

program as reference oracle (ground truth) and checks whether the obfuscated version preserves equivalent functionality, and (ii) metamorphic testing, which applies semantics-preserving transformations to the original program and checks if obfuscation violates expected behavior.

We evaluate OBsmith on two widely used obfuscators, Obfuscator.IO and JS-Confuser, generating 600

sketches using six popular LLMs. OBsmith fills these sketches and generates over 3,000 candidate programs and obfuscates them across seven obfuscation configurations. OBsmith uncovers 11 previously unknown correctness bugs. Under an equal program budget, five general purpose state-of-the-art JavaScript fuzzers (FuzzJIT, Jsfunfuzz, Superion, DIE, Fuzzilli) failed to detect these issues, highlighting OBsmith’s complementary focus on obfuscation-induced misbehavior. An ablation shows that all components except our generic MRs contribute to at least one bug class; the negative MR result suggests the need for obfuscator-specific metamorphic relations. Our results also seed a discussion on how to balance obfuscation presets and performance cost. We envision OBsmith as an important step towards automated testing and quality assurance of obfuscators and other semantic-preserving toolchains.

DOI File Attached

Shan JiangUniversity of Texas at AustinUnited States

## P4-SpecTec: Integrating a Language Mechanization Framework into the Real-World P4 Specification

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/161/P4-SpecTec-Integrating-a-Language-Mechanization-Framework-into-the-Real-World-P4-Spe)
DOI: [10.1145/3839535](https://doi.org/10.1145/3839535)

Programming languages evolve over time, but often without a complete and unambiguous definition of their syntax and semantics. Ambiguities and inconsistencies are silently introduced into specifications, and manifest as divergences between the specification, implementations, and formalizations that constitute the language ecosystem. Even in rare cases when a normative specification exists, like JavaScript and WebAssembly (Wasm), keeping the ecosystem in sync is a daunting task. Language mechanization frameworks address this problem by treating a mechanized specification as the single source of truth, from which implementations and documents are generated. Recently, this approach has been integrated into the actual JavaScript and Wasm specifications with ESMeta and Wasm-SpecTec, respectively. Despite these successes, it remains an open question how to extrapolate ESMeta and Wasm-SpecTec to other language specifications. Both framework designs leverage the existence of JavaScript and Wasm’s normative specifications, which is not the case for many languages.

As a first step towards addressing this question, we present P4-SpecTec, a language mechanization framework for the P4 programming language, as a case study of real-world adoption of language mechanization. P4 is a statically-typed domain-specific language for programming packet processors. It is evolving without a normative specification, thereby introducing inconsistencies and errors into the P4 ecosystem. From a mechanization framework perspective, P4 introduces unique challenges, in particular the requirement that its type system mechanization should be executable, which is not supported by either ESMeta or Wasm-SpecTec. To address this challenge, we introduce algorithmic inference rules as the primary instrument for mechanization, enabling the mechanized P4 static and dynamic semantics to be executed as a P4 type checker and interpreter, respectively. We mechanized the most recent P4 specification, and utilizing its executability, identified 24 bugs across the official P4 specification and the reference compiler. Furthermore, P4-SpecTec derives a specification document as prose algorithms, making it accessible to P4 developers. P4-SpecTec is conditionally adopted as the official P4 specification authoring toolchain. We share the lessons learned from our case study, to provide insights for integrating mechanization into real-world languages without normative specifications.

DOI

Jaehyun LeeKAISTRepublic of Korea

## Phaedrus: Predicting Dynamic Application Behavior with Lightweight Generative Models and LLMs

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/26/Phaedrus-Predicting-Dynamic-Application-Behavior-with-Lightweight-Generative-Models-)
DOI: [10.1145/3798225](https://doi.org/10.1145/3798225)

Application profiling is an indispensable technique for many software development tasks, such as code and memory layout optimizations, where optimization decisions are tailored to

specific program profiles. Unfortunately, modern application codebases exhibit highly variant behavior across different inputs, creating challenges for conventional profiling approaches that rely on a single representative execution instance. In this paper, we propose \textbf{Phaedrus}, a new \textit{compiler-assisted deep learning framework} designed to predict dynamic program behavior across varied execution instances, specifically focusing on dynamic function call prediction. These predicted call sequences are subsequently used to guide input-specific compiler optimizations, producing code specialized for each execution instance.

Traditional profile-guided optimization methods struggle with the input-dependent variability of modern applications, where profiling on different inputs yields divergent application behaviors. To address this, Phaedrus proposes two new approaches: \textit{Application Profile Synthesis (Dynamis)}, a profile-less approach where Large Language Models (LLMs) directly infer dynamic functions based on source code & static compiler analysis, bypassing the need for traditional profiling, and \textit{Application Profile Generalization (Morpheus)}, which uses generative models trained on compressed and augmented \textit{Whole Program Path} (WPP) based function profiles to predict application behavior under unseen inputs. Our experiments show that \textit{Phaedrus} accurately identifies the most frequently executed and runtime-dominated hotspot functions, accounting for up to 85–99% of total execution time. Leveraging these predictions, \textit{Phaedrus} enables superior profile-guided optimizations, delivering an average speedup of 6% (up to 25%) and a binary size reduction of 5.19% (up to 19%), without any program execution. In addition, \textit{Phaedrus} reduces WPP function profile sizes by up to $10^{7}\times$.

DOI

Bodhisatwa ChatterjeeNVIDIA, Georgia Institute of TechnologyUnited States

## PLEX: Normalization for Refinement Types

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/48/PLEX-Normalization-for-Refinement-Types)
DOI: [10.1145/3798248](https://doi.org/10.1145/3798248)

Refinement types often use SMT solvers to automate program verification.

However, since SMT solvers are first-order, verification of properties

that requires higher-order reasoning is not possible.

Proof by Logical Evaluation (PLE) is an algorithm that

provides a layer between refinement types and SMT solvers that

permits symbolic evaluation of functions, but it lacks support for

higher-order reasoning.

We introduce PLEX, an extension to PLE, that supports $\eta$-expansions,

$\beta$-reductions, and dependent

pattern matching. We prove that PLEX is sound and

terminating, describe its implementation in Liquid Haskell, and evaluate

it on examples that make essential use of

higher-order data, and as such they cannot be handled by PLE. The new

PLEX algorithm bridges the gap between higher-order languages and first-order

SMT solvers via refinement types.

Link to publication DOI

Alessio FerrariniIMDEA Software Institute; Universidad Politécnica de MadridSpain

## PRDTs: Composable Design and Verification of Consensus Protocols using Replicated Data Types

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/148/PRDTs-Composable-Design-and-Verification-of-Consensus-Protocols-using-Replicated-Dat)
DOI: [10.1145/3839522](https://doi.org/10.1145/3839522)

Consensus protocols are fundamental in distributed systems as they enable services with strong consistency properties. However, designing protocols optimized for specific use-cases under certain system assumptions is typically an error-prone process requiring expert knowledge. Furthermore, while most recent optimized protocols are variations of well-known algorithms like Paxos or Raft, they often necessitate complete re-implementations, potentially introducing new bugs and complicating the application of existing verification results. This approach impedes application-specific consistency protocols that can easily be amended or swapped out, depending on the given application and deployment scenario.

We propose Protocol Replicated Data Types (PRDTs), a novel programming model for implementing consensus protocols using replicated data types (RDTs). Inspired by the knowledge-based view of consensus, PRDTs employ RDTs to monotonically accumulate knowledge until agreement is reached. This approach allows for implementations focusing on high-level protocol logic that abstracts away network details and facilitates automated verification. Moreover, by applying existing algebraic composition techniques for RDTs in the PRDT context, we enable composable protocol building-blocks for implementing complex protocols. We present a formal model of our approach and implement a proof procedure that allows automated reasoning about the consensus safety of concrete PRDT implementations. Additionally, we demonstrate the applicability of our model in verified PRDT-based implementations of existing consensus protocols, and report empirical performance evaluation results. Our findings indicate that the PRDT approach offers enhanced flexibility and composability in protocol design, facilitates reasoning about correctness, and is suited for real-world adoption without intrinsic performance drawbacks.

DOI Pre-print

Julian HaasTechnische Universität DarmstadtGermany

## Probabilistic Floating-Point Round-Off Analysis via Concentration Inequalities

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/33/Probabilistic-Floating-Point-Round-Off-Analysis-via-Concentration-Inequalities)
DOI: [10.1145/3839447](https://doi.org/10.1145/3839447)

Floating-point round-off errors are ubiquitous in numerically intensive programs arising in fields such as scientific computing and optimization. As floating-point errors potentially lead to unexpected and catastrophic program failures, one must derive guaranteed round-off thresholds to ensure the correctness of these programs. However, deterministic round-off thresholds tend to be too conservative to be usable in practice, since they often involve large round-off errors that occur with small probability. Probabilistic thresholds relax deterministic ones by specifying that the probability of the round-off error exceeding a threshold is below a given confidence.

In this work, we propose a novel approach to probabilistic round-off analysis, by applying concentration inequalities over the Taylor expansion from FPTaylor (TOPLAS 2018). A major obstacle in applying concentration inequalities is that the Taylor expansion involves absolute value operators that make the calculation of the expected values of the first order partial differential terms difficult. Our first step to overcome this obstacle is a sound over-approximation that removes the absolute value operators in polynomial expressions. Then, we show how to handle fractional expressions by a transformation into polynomial case. Finally, we show how to improve our approach with range partitioning. Our approach is scalable since the key computational part is the calculation of expected values of polynomial expressions with independent variables, for which the linear and independence properties of expectation boost the computation. Experimental results show that our approach is orders of magnitude more time efficient, while producing thresholds with comparable precision against the state of the art.

DOI

Yichen TaoUniversity of MichiganUnited States

## Probabilistic Programming with Programmable Divide-Conquer-Combine Inference on Modern Hardware

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/159/Probabilistic-Programming-with-Programmable-Divide-Conquer-Combine-Inference-on-Moder)
DOI: [10.1145/3839533](https://doi.org/10.1145/3839533)

Universal probabilistic programming languages (PPLs) enable the specification of models with stochastic support structure. Posterior inference is notoriously hard for this class of models and remains difficult to accelerate on modern hardware. In response to these challenges, we introduce Upix - the first probabilistic programming system that realises the divide-conquer-combine (DCC) inference algorithm as a framework. In Upix, a model expressed in a universal PPL is automatically split into multiple sub-models with static support structure, which are then compiled with JAX for execution on accelerator hardware. The system allows extensive customisation of inference algorithms by incorporating established concepts from programmable inference literature. To evaluate our system, we implemented two existing DCC algorithms in Upix and instantiated three novel algorithms. We show that our implementation can result in better approximation quality compared to existing approaches by achieving up to 1070 times more computation within the same time budget. On machines with up to 64 CPU cores and 8 GPU devices, we demonstrate that Upix enables the scaling of inference algorithms to workloads that are impractically slow for CPUs and prior methods.

DOI Authorizer link

Markus BöckTU WienAustria

## Process-Centric Analysis of Agentic Software Systems

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/74/Process-Centric-Analysis-of-Agentic-Software-Systems)
DOI: [10.1145/3798271](https://doi.org/10.1145/3798271)

Agentic systems are modern software systems: they consist of orchestrated modules, expose interfaces, and are deployed in software pipelines. Unlike conventional programs, their execution, i.e., trajectories, is inherently stochastic and adaptive to the problems they are solving. Evaluation of such systems is often outcome-centric, i.e., judging their performance based on success or failure at the final step. This narrow focus overlooks detailed insights about such systems, failing to explain how agents reason, plan, act, or change their strategies. Inspired by the structured representation of conventional software systems as graphs, we introduce Graphectory to systematically encode the temporal and semantic relations in such software systems. Graphectory facilitates the design of process-centric metrics and analyses to assess the quality of agentic workflows.

Using Graphectory, we automatically analyze 4000 trajectories of two dominant agentic programming workflows, namely SWE-agent and OpenHands, with a combination of four backbone Large Language Models (LLMs), attempting to resolve SWE-bench Verified issues. Our fully automated analyses (completed within four minutes) reveal that: (1) agents using richer prompts or stronger LLMs exhibit more complex Graphectory, reflecting deeper exploration, broader context gathering, and more thorough validation before patch submission; (2) agents’ problem-solving strategies vary with both problem difficulty and the underlying LLM—for resolved issues, the strategies often follow coherent localization–patching–validation steps, while unresolved ones exhibit chaotic, repetitive, or backtracking behaviors; and (3) even when successful, agentic programming systems often display inefficient processes, leading to unnecessarily prolonged trajectories.

We also implement a novel technique for real-time construction and analysis of Graphectory and Langutory during the agent’s execution to flag trajectory issues. Upon detecting such issues in the trajectory, the proposed technique notifies the agent with a diagnostic message and, when applicable, rolls back the trajectory. The experimental results show that online monitoring and process-centric analysis, when accompanied by appropriate interventions, can improve resolution rates by 6.9%-23.5% across models for problematic instances, while significantly shortening trajectories with near-zero overhead.

DOI

Shuyang LiuUniversity of Illinois at Urbana-ChampaignUnited States

## Prosecutor: Bayesian Counterfactual Fault Localization

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/95/Prosecutor-Bayesian-Counterfactual-Fault-Localization)
DOI: [10.1145/3839469](https://doi.org/10.1145/3839469)

Bayesian reasoning has emerged as a promising approach to fault localization, where the introduction of errors and their subsequent propagation through faulty executions is treated as a stochastic process. One can then perform Bayesian inference on a probabilistic model encoding the program execution to associate individual statements and values with a posterior probability of being erroneous. In this paper, we propose a new graph representation that effectively models error propagation through failing program executions. This structure, which we call the Error Propagation Graph (EPG), extends prior probabilistic approaches by incorporating richer inter-procedural relationships and accounting for the influence of unexplored control-flow branches that may affect variable values. We also show how EPGs can be constructed efficiently and compactly, and how this structure enables the selection of a set of counterfactual experiments, each involving artificially flipping a suspicious branch predicate at runtime and observing its downstream effect on the test outcome. The results of these experiments provide additional evidence that can be incorporated into the EPG to confirm or refute the model's initial suspiciousness estimates. We have implemented this technique in a tool named Prosecutor and evaluated it on 470 buggy versions of 13 projects from the Defects4J benchmark suite. Our experimental evaluation shows that Prosecutor places 40% of the true fault locations within its top-3 predictions. The technique also significantly outperforms a diverse set of baselines by identifying at least 10%, 11%, 15%, and 19% more buggy statements than each of the baselines in its top-1, top-3, top-5, and top-10 predictions, respectively.

DOI

Sara BaradaranUniversity of Southern CaliforniaUnited States

## Prunario: Testing Autonomous Driving Systems by Pruning Likely Redundant Scenarios

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/62/Prunario-Testing-Autonomous-Driving-Systems-by-Pruning-Likely-Redundant-Scenarios)
DOI: [10.1145/3798262](https://doi.org/10.1145/3798262)

We present Prunario, a novel technique for effectively testing autonomous driving systems (ADS). Ensuring the safety of ADS is critical, as their failures can lead to severe casualties. While ADS testing methods have advanced in recent years, they remain unsatisfactory in generating diverse test scenarios that induce distinct driving behaviors-a key requirement for thoroughly evaluating ADS across different situations. To address this, Prunario employs a novel simulation prediction technique to estimate ADS runtime behavior and prune redundant test scenarios that yield similar driving records. Experimental results demonstrate Prunario's effectiveness: it uncovered 23 previously undetected bugs in an industrial-strength ADS and outperformed three state-of-the-art testing techniques.

DOI

Minsu KimKorea UniversityRepublic of Korea

## Pyriscope: Precise and Low-Overhead Python Control Flow Tracing via Sparse Hardware-Based Events

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/105/Pyriscope-Precise-and-Low-Overhead-Python-Control-Flow-Tracing-via-Sparse-Hardware-B)
DOI: [10.1145/3839479](https://doi.org/10.1145/3839479)

Capturing the control-flow and/or coverage profiles of Python code becomes a pressing need for Python development community, which is commonly used in a wide spectrum of

tasks including program testing/fuzzing, debugging, understanding, and optimizations.

Existing tracing approaches either suffer from prohibitively high overhead or only collect approximate information, which cannot satisfy the practical requirements.

In this paper, we propose to leverage modern hardware tracing modules to achieve precise and low-overhead control-flow tracing for Python programs.

To this goal, we develop Pyriscope on top of CPython runtime by integrating the effective trace pruning and efficient analysis techniques.

Evaluation results demonstrate the efficacy of our system.

It incurs an average overhead of only 2.99% for rich-informative control-flow tracing, which is orders of magnitude smaller than that of the state of the arts.

DOI

Xinchen YaoNanjing UniversityChina

## Quantum Monte Carlo Estimation via Probabilistic Programming

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/89/Quantum-Monte-Carlo-Estimation-via-Probabilistic-Programming)
DOI: [10.1145/3839463](https://doi.org/10.1145/3839463)

Monte Carlo methods are fundamental to finance, system verification, and scientific simulation, but converge slowly: achieving an additive error of $\epsilon$ requires $O(1/\epsilon^2)$ samples. Quantum Amplitude Estimation (QAE) offers a quadratic speedup by encoding the target probabilistic model into a quantum circuit. However, constructing such a circuit demands low-level quantum expertise, and existing tools for this task all sacrifice at least one of generality, usability, or efficiency.

To address these, we design QPPL (Quantum Probabilistic Programming Language), a simple imperative language, and a compiler that translates probabilistic programs into quantum circuits. The key insight is that the circuit construction amounts to specifying a probability distribution, precisely the task that \emph{probabilistic programming} addresses. QPPL achieves \emph{generality} by supporting joint distributions, conditional updates, dynamic probabilities, and real-valued expectations in a single language; \emph{usability} by offering a sequential, imperative syntax with named variables and direct arithmetic that hides all quantum details; and \emph{efficiency} by modularly compiling each construct into reversible circuit primitives, achieving scalable circuit synthesis. We prove that the compilation is semantics-preserving. On benchmarks spanning finance and probabilistic model checking, QPPL is the only tool that covers all benchmarks, while producing circuits with up to 8.8× fewer gates and 26× shallower depth than existing tools.

DOI

Seungmin JeonKAISTRepublic of Korea

## Random Testing via Runtime Abstract Interpretation

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/139/Random-Testing-via-Runtime-Abstract-Interpretation)
DOI: [10.1145/3839513](https://doi.org/10.1145/3839513)

Property-based testing of C programs can be automated by synthesizing random input generators from separation-logic specifications. Existing work in this space, such as the Bennet testing tool, uses randomized backtracking search, generating random values and checking them against constraints, backtracking on failure. Although this approach performs well on simple recursive heap structures, it struggles as constraints grow more complex, particularly when they involve pointer arithmetic—as, for example, in the many forms of specialized storage allocators that arise in low-level systems software. Existing work uses targeted optimizations and heuristics to satisfy specific classes of constraints, but this requires continual expansion as new special cases arise, resulting in complex tools.

We reframe generation as the iterative refinement of abstract domain elements, where sampling a concrete value is the final refinement. By applying abstract interpretation at runtime to obtain an abstract element, we obtain a lightweight form of constraint solving and propagation that enables randomized testing of programs with complex preconditions. We identify three strategies for applying abstract interpretation: (1) speculative refinement, refining abstract elements before sampling based on immediately following constraints, (2) corrective refinement, calculating “desired” abstract elements from information gleaned from failed constraints, and (3) cascading propagation, propagating information from failures to components of compound expressions. We formalize these ideas in a generator DSL whose monadic semantics are parametric over abstract domains.

We implement this DSL in a new tool called Lucas and evaluate it on sixteen workloads: the six original case studies from the Bennet paper, six position-independent data structures, and four free-list allocators. Comparing configurations with and without refinement, we find that refinement finds bugs in all four allocators and in two of the position-independent data structures that Bennet-style random backtracking fails to find.

DOI

Zain K AamerUniversity of PennsylvaniaUnited States

## RandSet: Randomized Corpus Reduction for Fuzzing Seed Scheduling

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/57/RandSet-Randomized-Corpus-Reduction-for-Fuzzing-Seed-Scheduling)
DOI: [10.1145/3798257](https://doi.org/10.1145/3798257)

Seed explosion is a fundamental problem in fuzzing seed scheduling. It occurs when a fuzzer maintains a corpus with a huge number of seeds and fails to choose a promising one. Existing seed scheduling works focus on seed prioritization but suffer from the seed explosion since the seed corpus size is still huge. We tackle seed explosion from a new perspective, corpus reduction, i.e., compute a seed corpus subset. Corpus reduction can eliminate redundant seeds in the corpus and significantly reduce corpus size. However, this could lead to poor diversity in seed selection and severely impact the fuzzing performance. Meanwhile, effective corpus reduction incurs large runtime overhead. In practice, it’s challenging to adopt corpus reduction in fuzzing seed scheduling. Prior techniques like cull_queue, AFLCmin and MinSet all suffer from poor seed diversity. AFL-Cmin and MinSet incur prohibitive runtime overhead and are hence only applicable to one-time task initial seed selection rather than high-frequency seed scheduling.

We propose a novel randomized corpus reduction technique, RandSet, that can reduce the corpus size and yield diverse seed selection simultaneously. Meanwhile, the runtime overhead of RandSet is minimal, suiting a high-frequency seed scheduling task. Our key insight is to introduce randomness into corpus reduction so as to enjoy the two benefits of a randomized algorithm: randomized output (i.e., diverse seed selection) and low runtime overhead. Specifically, we formulate the corpus reduction in seed scheduling as a classic set cover problem and compute a randomized subset of seed corpus as a set cover to cover all features of the entire corpus. We then develop a novel seed scheduling approach using the randomized corpus subset. Our technique can effectively mitigate seed explosion by scheduling a small and randomized subset of the corpus rather than the entire corpus.

We implement RandSet on three popular fuzzers: AFL++, LibAFL and Centipede to showcase its general algorithmic design. We perform a comprehensive evaluation of RandSet on three benchmarks: standalone programs, FuzzBench and Magma. Our evaluation results show that RandSet can achieve significantly more diverse seed selection compared with other corpus reduction techniques. RandSet also yields high reduction ratio, achieving an average subset ratio of 4.03% and 5.99% after corpus reduction in terms of standalone programs and FuzzBench programs. In terms of fuzzing performance gain from our randomized corpus reduction, RandSet achieves a 16.58% gain on standalone programs and up to 3.57% gain on FuzzBench programs in AFL++. RandSet triggers up to 7 more ground-truth bugs than the state-of-the-art fuzzer on Magma, while introducing only 3.93% overhead on standalone programs and as low as 1.17% overhead on FuzzBench.

DOI

Yuchong XieHong Kong University of Science and TechnologyChina

## RAT-CAT-SAT: Model Checking Memory Consistency Models

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/9/RAT-CAT-SAT-Model-Checking-Memory-Consistency-Models)
DOI: [10.1145/3798208](https://doi.org/10.1145/3798208)

We present a model checking approach for axiomatic memory consistency models written in the language CAT.

It can prove properties of single memory models like the monotonicity of barriers, and also compare models like TSO and ARM.

To achieve this expressiveness, our approach supports the full rational fragment of CAT.

We not only support the Kleene star operation, composition, and union to define relations in a memory model, but also, for the first time, intersection, converse, and the construction of relations from sets.

Our model checking approach for memory consistency models is logical in nature: we formulate the problem as satisfiability in a logical theory of relations.

Our technical contribution is then a new theory solver that is sound, complete, and optimal from a complexity point of view.

At the heart of our solver is a cyclic proof system that can detect invariants on-the-fly.

This allows us to terminate early not only in the case that a model has been found, but also in the case of unsatisfiability.

Our solver is easy to implement and easy to combine with heuristics.

We have implemented a combination with counterexample-guided abstraction refinement, and exercised the prototype on a number of benchmarks - with promising results.

DOI

Jan GrünkeTU BraunschweigGermany

## Reducing Hallucinations in LLM-Generated Code via Semantic Triangulation

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/151/Reducing-Hallucinations-in-LLM-Generated-Code-via-Semantic-Triangulation)
DOI: [10.1145/3839525](https://doi.org/10.1145/3839525)

Large language models (LLMs) can generate executable code from natural language descriptions, but the resulting programs frequently contain bugs due to hallucinations. In the absence of formal specifications, existing approaches attempt to assess correctness using LLM-generated proxies such as tests or auto-formalized specifications. However, these proxies are produced by the same imperfect models and thus often corroborate rather than catch errors, especially when the model exhibits correlated errors. We introduce semantic triangulation, a theory-grounded framework that decorrelates model errors by transforming the original problem into a dissociative variant—one likely requiring a fundamentally different algorithm—and checks consistency between independently sampled solutions to both problems. We identify theoretical requirements for this framework, and we prove that under a formal model of LLM hallucinations, these properties confer higher confidence in program correctness. We instantiate the framework through four concrete triangulation methods based on problem inversion, decomposition, and solution enumeration. Evaluated on LiveCodeBench and CodeElo across GPT-4o, DeepSeek-V3, and Gemini 2.5 Flash, our tool increases the probability of selecting a correct program by 16% over baselines (test generation, metamorphic testing, and auto-formalized specifications) and achieves 7% higher reliability and 7% higher F1 score in selection-or-abstention scenarios, while being the only method that consistently handles inexact problems admitting multiple valid solutions.

DOI

Yihan DaiPeking UniversityChina

## Refined² Environment Classifiers

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/119/Refined-Environment-Classifiers)
DOI: [10.1145/3839493](https://doi.org/10.1145/3839493)

MetaML-style multi-stage programming (MSP) supports quasi-quotation-based code generation, runtime execution of generated code, and cross-stage persistence (CSP). However, its interaction with computational effects is subtle: mutable state can cause scope extrusion, where generated code escapes the scope of variables on which it depends.

This paper presents a type system for MetaML-style MSP with mutable state that statically rules out harmful scope extrusion while supporting multi-level code generation, runtime execution, and a variant of CSP. Our system builds on refined environment classifiers (RECs), a discipline that annotates code types with the variable scopes on which generated code depends. To scale RECs to the MetaML-style setting, we refine classifiers so that they track not only variable scopes, but also the scopes of classifiers themselves. Further, we integrated polymorphism over classifiers, enabling more general and reusable code generation patterns in a multi-level setting.

For the resulting system, we define an operational semantics via a definitional interpreter and prove type soundness and safety of offline code generation, showing that generated code can be extracted as standalone well-typed programs. We provide working implementations and mechanized proofs in Rocq.

DOI Pre-print

Yuito MuraseKyoto UniversityJapan

## Reframing Paths as Logic: Semantic Segmentation for Vulnerability Detection

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/70/Reframing-Paths-as-Logic-Semantic-Segmentation-for-Vulnerability-Detection)
DOI: [10.1145/3798272](https://doi.org/10.1145/3798272)

Path-sensitive vulnerabilities, such as use-after-free, integer overflows, and command injection, pose significant challenges for traditional static analysis tools, which often face trade-offs between precision, scalability, and interpretability. To address these challenges, we present SEVDF (Semantic-Enhanced Vulnerability Detection Framework), a novel methodology that integrates may-analysis taint propagation with large language models (LLMs) to detect path-related vulnerabilities in large C/C++ codebases. SEVDF begins by constructing a program dependency graph and performing a sound but incomplete taint analysis to extract all potential vulnerable paths. After segmentation, deduplication, feasibility check, and semantic summarization by LLMs, the vulnerable paths are reformed and confirmed with LLMs for their inter-procedural feasibility and semantic consistency.

We evaluate SEVDF on the Juliet Test Suite (thirteen representative CWE categories) and a curated real-world dataset of 71 vulnerabilities across 9 projects. SEVDF consistently outperforms the default CodeQL rules, CodeQL rules with all unnecessary constraints removed, and three open-source detectors, which are Infer, Cppcheck and CodeChecker. SEVDF is able to achieve 100% precision on several CWEs while maintaining or improving recall on Juliet benchmark. Moreover, our segment-based design reduces the analysis workload for LLMs by 90.6% compared to direct-path prompting through Logic Unit deduplication, making SEVDF cost-effective for large-scale deployment. Finally, SEVDF uncovered and reported 29 0-day vulnerabilities (12 confirmed to date), including 3 CVEs in VirtualBox, demonstrating practical value.

DOI

Zong CaoImperial Global Singapore; Nanyang Technological UniversitySingapore

## Relight: Simple User-Level Checkpointing and Fast-Forward Replay for Distributed Task-Based Systems

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/108/Relight-Simple-User-Level-Checkpointing-and-Fast-Forward-Replay-for-Distributed-Task)
DOI: [10.1145/3839482](https://doi.org/10.1145/3839482)

Checkpointing, or periodic saving of program state to storage, is the de facto standard technique used to mitigate risks of nondeterministic bugs, hardware faults, and job wall-time limits in long-running programs. Traditional approaches require users to manually manage the migration of data to and from storage when capturing checkpoints and when resuming execution. However, for task-based programs, where the user has already factored the computation into tasks and the program data into collections, sufficient information is available to automatically capture and resume from checkpoints with minimal code changes. We present Relight, the first framework for automatic, distributed checkpointing of task-based programs that provides an efficient fast-forward replay for full job recovery. On a set of already-optimized benchmarks, we demonstrate that Relight delivers checkpointing performance and scalability comparable to the original, unmodified codes when running on up to 512 nodes of the Piz Daint supercomputer.

DOI

Elliott SlaughterSLAC National Accelerator LaboratoryUnited States

## Revisiting Row Polymorphism for Set-Theoretic Types

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/131/Revisiting-Row-Polymorphism-for-Set-Theoretic-Types)
DOI: [10.1145/3839505](https://doi.org/10.1145/3839505)

Set-theoretic types support expressive record types through unions, intersections, and negations, but they lack the row polymorphism needed to type operations that propagate unknown fields across records. Prior work addresses this by allowing Boolean combinations of rows in type substitutions, which complicates the formalism and prevents the tallying algorithm from being complete. We propose an alternative: instead of enriching substitutions, we allow Boolean combinations of row variables directly within record type constructors, where the tail of a record has the same shape as any field. This design keeps substitutions simple—a row variable maps to a single row—and yields a natural extension of the subtyping and tallying algorithms. Tallying is complete for all solutions whose rows are constant over labels not mentioned in the constraints. We implement our approach in the set-theoretic type library SSTT and the type checker MLsem, providing the first implementation of a type system that combines semantic subtyping with row polymorphism. We demonstrate the expressiveness of the system by encoding several data structures from the R programming language: heterogeneous lists, variadic function arguments, and class-based dispatch.

DOI

Mickaël LaurentCharles UniversityCzechia

## RGSep under Release/Acquire Consistency

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/133/RGSep-under-Release-Acquire-Consistency)
DOI: [10.1145/3839507](https://doi.org/10.1145/3839507)

RGSep is a program logic for reasoning about the correctness of concurrent programs

that combines rely-guarantee reasoning and separation logic.

Although RGSep was initially developed for sequential consistency,

we show that it is also sound under the much weaker release-acquire (RA) consistency model,

which is a well-behaved subset of the C++11 concurrency model.

Our result provides a simpler way to reason about RA programs

than the state-of-the-art program logics that support weak memory consistency models.

DOI

Ellen ArltMPI-SWSGermany

## Scylla: Translating an Applicative Subset of C to Safe Rust

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/30/Scylla-Translating-an-Applicative-Subset-of-C-to-Safe-Rust)
DOI: [10.1145/3798229](https://doi.org/10.1145/3798229)

Distinguished Paper

The popularity of the Rust language continues to explode; yet, many critical codebases remain authored in C. Automatically translating C to Rust is thus an appealing course of action. Several works have gone down this path, handling an ever-increasing subset of C through a variety of Rust features, such as unsafe. While the prospect of automation is appealing, producing code that relies on unsafe negates the memory safety guarantees offered by Rust, and therefore the main advantages of porting existing codebases to memory-safe languages. We instead advocate for a different approach, where the programmer iterates on the original C, gradually making the code more structured until it becomes eligible for compilation to safe Rust. This means that redesigns and rewrites can be evaluated incrementally for performance and correctness against existing test suites and production environments.

Compiling structured C to safe Rust relies on the following contributions: a type-directed translation from (a subset of) C to safe Rust; a novel static analysis based on “split trees” which allows expressing C’s pointer arithmetic using Rust’s slices and splitting operations; an analysis that infers which borrows need to be mutable; and a compilation strategy for C pointer types that is compatible with Rust’s distinction between non-owned and owned allocations. We evaluate our approach on real-world cryptographic libraries, binary parsers and serializers, and a file compression library. We show that these can be rewritten to Rust with small refactors of the original C code, and that the resulting Rust code exhibits similar performance characteristics as the original C code. As part of our translation process, we also identify and report undefined behaviors in the bzip2 compression library and in Microsoft’s implementation of the FrodoKEM cryptographic primitive.

DOI

Aymeric FromherzInriaFrance

## Seeking Evidence of Further Optimization: Detecting Missed Optimizations through Compiler’s Native Analyses

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/80/Seeking-Evidence-of-Further-Optimization-Detecting-Missed-Optimizations-through-Comp)
DOI: [10.1145/3839454](https://doi.org/10.1145/3839454)

Compilers are central to software performance, yet even mature optimization pipelines such as LLVM's and GCC's often miss optimization opportunities. Existing approaches for detecting missed compiler optimizations are constrained by the challenge of reliably determining whether a specific optimization has been applied, leading to a fundamental weakness in their ability to generalize to real-world software.

This paper presents a new perspective for detecting missed compiler optimizations.

The key idea is utilizing compiler's native analyses to directly examine the compiler's optimized output and identify code regions that remain further optimizable—evidence that some optimization opportunities were missed.

We develop two strategies to realize this idea:

one that queries analyses independent of the missed optimization, effectively leveraging their otherwise unused reasoning results, and another that rewrites code into semantics-preserving forms to activate otherwise incompatible analyses.

We conduct an extensive evaluation of our approach on LLVM using all 219 projects from LLVM Opt Benchmark, a suite used by LLVM developers to measure the performance impact of compiler updates on real-world software.

Across these programs, our tool discovers 31,616 missed optimization opportunities. By analyzing them, we have identified and reported 25 issues to LLVM developers; 20 have already been patched or confirmed. Applying LLVM official patches to our reported issues consistently yielded runtime speedups of up to 12.96% for affected software and compile-time reductions of up to 7.55%.

DOI

Yi ZhangNanjing UniversityChina

## Semantics for 2D Rasterization

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/97/Semantics-for-2D-Rasterization)
DOI: [10.1145/3839471](https://doi.org/10.1145/3839471)

Rasterization is the process of determining the color of every pixel drawn by an application.

Powerful rasterization libraries like Skia, CoreGraphics, and Direct2D put exceptional effort into

drawing, blending, and rendering efficiently. Yet applications are still hindered by the inefficient

sequences of instructions that they ask these libraries to perform. Even Google Chrome, a highly

optimized web browser co-developed with the Skia rasterization library, still produces inefficient

instruction sequences even on the top 100 most visited websites. The underlying reason for this

inefficiency is that rasterization libraries have complex semantics and opaque and non-obvious

execution models.

To address this issue, we introduce μSkia, a formal semantics for the Skia 2D graphics library, and

mechanize this semantics in Lean. μSkia covers language and graphics features like canvas state, the

layer stack, blending, and color filters, and the semantics itself is split into three strata to

separate concerns and enable extensibility. We then identify four patterns of sub-optimal Skia code

produced by Google Chrome, and then write replacements for each pattern. μSkia allows us to verify

that the replacements are correct, including identifying numerous tricky side conditions. We then

develop a high-performance Skia optimizer that applies these patterns to speed up rasterization. On

139 Skia programs gathered from the top 100 websites, this optimizer yields a speedup of 1.12× over

Skia's most modern GPU backend, while taking just 0.03 ms for optimization. The speedups persist

across a variety of websites, Skia backends, and GPUs. To provide true, end-to-end verification,

optimization traces produced by the optimizer are loaded back into the μSkia semantics and

translation validated in Lean.

DOI Pre-print

Bhargav KulkarniUniversity of UtahUnited States

## Semi-declarative Language for Combinatorial Search

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/157/Semi-declarative-Language-for-Combinatorial-Search)
DOI: [10.1145/3839531](https://doi.org/10.1145/3839531)

Combinatorial search—finding solutions that meet constraints within an exponentially large space of candidates—underpins problems from hardware verification to scheduling and combinatorial design. The most successful approach in practice is Propositional Satisfiability (SAT) solving, but modelling a problem for a SAT solver requires manually translating high-level requirements into conjunctions of boolean clauses, a tedious step that sacrifices clarity and modularity. Answer Set Programming (ASP) offers a higher-level alternative, with a rule-based language whose variables and finite-domain reasoning yield more compact problem descriptions that can be automatically compiled into low-level solver input. Yet, ASP has its own shortcomings: its semantics, defined via a notion of stable models, is hard to build intuition for; it does not allow arbitrary first-order logic formulas as constraints; and its programs tend to be monolithic, making modular design and reuse difficult.

We propose SetLah!, a semi-declarative language for combinatorial search that addresses the shortcomings of both SAT and ASP. A SetLah! program is a sequence of stratified blocks, each containing rules that define the search space and arbitrary first-order logic constraints that prune it. This block structure enables modular problem decomposition, allowing for an intuitive semantics: candidate solutions are generated and filtered block by block. We built a compiler from SetLah! programs into ASP, allowing us to take full advantage of the existing efficient ASP solvers, while also automatically optimising the generated encodings. Our empirical evaluation demonstrates that SetLah! offers substantially more concise and intuitive specifications for common combinatorial search problems, and its compiled ASP encodings can significantly outperform SAT-based tools.

DOI

Ziyi YangNational University of SingaporeSingapore

## Sound and Complete Invariant-Based Heap Encodings

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/29/Sound-and-Complete-Invariant-Based-Heap-Encodings)
DOI: [10.1145/3798228](https://doi.org/10.1145/3798228)

Verification of programs operating on heap-allocated data structures, for instance lists or trees, poses significant challenges due to the potentially unbounded size of such data structures.We present time-indexed heap invariants, a novel invariant-based heap encoding leveraging uninterpreted predicates and prophecy variables to reduce verification of heap-manipulating programs to verification of programs over integers only. Our encoding of heap is general and agnostic to specific data structures. To the best of our knowledge, our approach is the first heap invariant-based method that achieves both soundness and completeness. We provide formal proofs establishing the correctness of our encodings. Through an experimental evaluation, we demonstrate that time-indexed heap invariants significantly extend the capability of existing verification tools, allowing automatic verification of programs with heap that were previously out of reach for state-of-the-art tools.

Link to publication DOI Pre-print

Zafer EsenUppsala UniversitySweden

## Sound Enforcement of Dynamic Release Information Flow Policy

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/118/Sound-Enforcement-of-Dynamic-Release-Information-Flow-Policy)
DOI: [10.1145/3839492](https://doi.org/10.1145/3839492)

Information flow analysis is the de facto method of assessing confidentiality and integrity issues. However, the widespread adoption of information flow analysis in real-world systems is still lacking, partly due to a fundamental gap between theory and practice: the dynamic nature of security concerns in real-world systems goes beyond the scope of existing techniques that assume a static policy (i.e., data secrecy does not change).

Recognizing the fundamental gap, a substantial amount of research has studied various aspects of it (e.g., enabling declassification, endorsement, and revocation policies). A recent work takes a step further by formalizing a promising end-to-end policy called dynamic release that unifies prior formalizations by allowing information flow restrictions to downgrade and upgrade in arbitrary ways. However, how to soundly enforce the powerful dynamic release policy is still an open question.

In this paper, we present the first type system that enforces dynamic release policy and formally prove its soundness. More specifically, we (1) formalize a core language that enables dynamic release policy, (2) develop a type system that checks dynamic release policy, (3) develop new proof techniques and formally prove that the type system enforces dynamic release policy, and (4) implement a prototype of the type system as an extension to the Rust language, along with case studies on a conference reviewing system and Civitas.

DOI Pre-print

Jeffrey ChingDuke UniversityUnited States

## Sound State Encodings in Translational Separation Logic Verifiers

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/88/Sound-State-Encodings-in-Translational-Separation-Logic-Verifiers)
DOI: [10.1145/3839462](https://doi.org/10.1145/3839462)

Automated program verifiers are often organized into a front-end, which encodes an input program into an intermediate verification language (IVL), and a back-end, which proves that the IVL program is correct. Soundness of such translational verifiers requires that the back-end verification is sound and that correctness of the IVL program implies correctness of the input program. Existing formalizations for translational verifiers based on separation logic target the former, but support the latter only under the strong assumption that there exists a separation logic for the input program with the same state model as the IVL. This assumption is unrealistic in practice, especially since the state model also defines the supported separation logic resources.

We present the first formal framework for proving the soundness of translational separation logic verifiers with non-trivial state encodings. To be applicable to various front-ends and IVLs, our framework only assumes the existence of a homomorphic encoding relation between the front-end and IVL state models. At the core of our framework is a novel condition, backward satisfiability, which is crucial to guarantee the soundness of the front-end translation. We formalize our framework for front-end verifiers based on concurrent separation logic and separation logic IVLs, such as Raven, VeriFast, and Viper. We demonstrate its expressiveness by proving soundness for three common state encodings. Our framework and all proofs are formalized in Isabelle/HOL.

DOI

Hongyi LingETH ZurichSwitzerland

## Spatial and Temporal Decomposition for Faster Translation Validation

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/138/Spatial-and-Temporal-Decomposition-for-Faster-Translation-Validation)
DOI: [10.1145/3839512](https://doi.org/10.1145/3839512)

Translation validation is a critical tool in program analysis: when a program $P$ is transformed into a new program $P'$, translation validation asks whether $P$ and $P'$ have the same semantics. It serves as a middle ground between compiler testing and formal verification, capable of proving that a particular run of a compiler produced correct results. However, one bottleneck holds back wider adoption of translation validation: performance. State-of-the-art tools frequently time out or require extensive manual engineering to adapt to specific use cases. In this paper, we propose a new approach to improving the scalability of translation validation by decomposing the problem along two axes. Our primary contribution is a method for harnessing compiler information to extract subprograms whose equivalence result implies equivalence of the overall transformation (the spatial axis). We augment this method by utilizing compiler information to dynamically group transformation passes for validation (the temporal axis). Our evaluation demonstrates that this approach validates 10% of translations that existing approaches fail to validate, and speeds up validation by up to $2.4\times$.

DOI

Benjamin MikekGeorgia Institute of TechnologyUnited States

## Speak Now: Safe Actor Programming with Multiparty Session Types

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/67/Speak-Now-Safe-Actor-Programming-with-Multiparty-Session-Types)
DOI: [10.1145/3798267](https://doi.org/10.1145/3798267)

Actor languages such as Erlang and Elixir are widely used for implementing scalable and reliable distributed applications, but the informally-specified nature of actor communication patterns leaves systems vulnerable to costly errors such as communication mismatches and deadlocks. \emph{Multiparty session types} (MPSTs) rule out communication errors early in the development process, but until now, the many-sender, single-receiver nature of actor communication has made it difficult for actor languages to benefit from session types.

This paper introduces Maty, the first actor language design supporting both \emph{static} multiparty session typing and the full power of actors taking part in \emph{multiple sessions}. Maty therefore combines the error prevention mechanism of session types with the scalability and fault tolerance of actor languages. Our main insight is to enforce session typing through a flow-sensitive effect system, combined with an event-driven programming style and first-class message handlers. Using MPSTs allows us to guarantee communication safety: a process will never send or receive an unexpected message, nor will a session get stuck because an actor is waiting for a message that will never be sent. We extend Maty to support Erlang-style supervision and cascading failure, and show that this preserves Maty's strong metatheory. We implement Maty in Scala using an API generation approach, and demonstrate the expressiveness of our model by implementing a representative sample of the widely-used Savina actor benchmark suite; an industry-supplied factory scenario; and a chat server.

DOI

Simon FowlerUniversity of GlasgowUnited Kingdom

## Specy: Learning Specifications for Distributed Systems from Event Traces

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/10/Specy-Learning-Specifications-for-Distributed-Systems-from-Event-Traces)
DOI: [10.1145/3798209](https://doi.org/10.1145/3798209)

Reasoning about the correctness of distributed systems is a significant challenge, with precise correctness specifications serving as an essential prerequisite to verification. However, identifying and formulating specifications remains a major hurdle for developers in practice. Specy addresses this challenge by automatically learning specifications from observable event traces generated by message exchanges in distributed systems. The system employs a specialized grammar tailored for event-based specifications, incorporating support for quantifiers over events – a capability essential for capturing the complex behavioral patterns inherent in distributed protocols. Specy utilizes a novel learning procedure that combines grammar-based enumerative search with dynamic learning from event traces, providing effective control over the specification search. We evaluated Specy on established distributed protocols and industrial case studies, demonstrating its ability to successfully learn important protocol specifications. Specy can discover previously unidentified specifications overlooked by developers, automatically derive inductive invariants that were previously constructed manually for verification purposes, and, through run-time monitoring in production systems, reveal gaps in testing coverage – highlighting opportunities to leverage specifications in practice.

DOI Pre-print

Mike HePrinceton UniversityUnited States

## Static Factorisation of Probabilistic Programs with User-Labelled Sample Statements and While Loops

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/24/Static-Factorisation-of-Probabilistic-Programs-with-User-Labelled-Sample-Statements-a)
DOI: [10.1145/3798223](https://doi.org/10.1145/3798223)

It is commonly known that any Bayesian network can be implemented as a probabilistic program, but the reverse direction is not so clear.

In this work, we address the open question to what extent a probabilistic program with user-labelled sample statements and while loops - features found in languages like Gen, Turing, and Pyro - can be represented graphically.

To this end, we extend existing operational semantics to support these language features.

By translating a program to its control-flow graph, we define a sound static analysis that approximates the dependency structure of the random variables in the program.

As a result, we obtain a static factorisation of the implicitly defined program density, which is equivalent to the known Bayesian network factorisation for programs without loops and constant labels, but constitutes a novel graphical representation for programs that define an unbounded number of random variables via loops or dynamic labels.

We further develop a sound program slicing technique to leverage this structure to statically enable three well-known optimisations for the considered program class:

we reduce the variance of gradient estimates in variational inference and we speed up both single-site Metropolis Hastings and sequential Monte Carlo.

These optimisations are proven correct and empirically shown to match or outperform existing techniques.

DOI Authorizer link

Markus BöckTU WienAustria

## Symbolic Basic Block Profiling for Machine Learning Kernels

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/109/Symbolic-Basic-Block-Profiling-for-Machine-Learning-Kernels)
DOI: [10.1145/3839483](https://doi.org/10.1145/3839483)

Current basic block profiling techniques obtain the count of executions of each basic block in a program using dynamic instrumentation. These profiling counters create runtime overheads and also require the execution of the program, which, for large input sizes, can take substantial time. We propose symbolic program profiling that generates symbolic formulae for a basic block’s count with inputs as the independent variables. Our technique is limited in applicability to a certain class of programs, namely machine learning (ML) kernels. We implement our technique in the LLVM compiler and evaluate it on 78 ML operators from 50 different ML models. These operators are generated by TVM, a machine learning compiler. Our symbolic profiles deliver exactly the same results as dynamic instrumentation for 73 out of 78 kernels with a median speedup of 15093×.

DOI

Jingyu QiuUniversity of RochesterUnited States

## SymGPT: Auditing Smart Contracts via Combining Symbolic Execution with Large Language Models

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/18/SymGPT-Auditing-Smart-Contracts-via-Combining-Symbolic-Execution-with-Large-Language)
DOI: [10.1145/3798217](https://doi.org/10.1145/3798217)

To govern smart contracts running on Ethereum,

multiple Ethereum Request for Comment (ERC) standards have

been developed, each defining a set of rules governing contract behavior.

Violating these rules can cause

serious security issues and financial losses, signifying the importance

of verifying ERC compliance. Today's practices of such verification include manual audits, expert-developed program-analysis tools, and large language models (LLMs), all of which remain ineffective at detecting ERC rule violations.

This paper introduces \emph{SymGPT\xspace},

a tool that combines LLMs with

symbolic execution to automatically

verify smart contracts' compliance with ERC rules.

We begin by empirically analyzing 132 ERC rules from three major

ERC standards, examining their content, security implications,

and natural language descriptions. Based on this study,

SymGPT\xspace instructs an LLM to translate ERC rules into a domain-specific language,

synthesizes constraints from the translated rules to model potential rule violations,

and performs symbolic execution for violation detection.

Our evaluation shows that SymGPT\xspace identifies 5,783 ERC rule violations

in 4,000 real-world contracts, including 1,375 violations with

clear attack paths for financial theft.

Furthermore, SymGPT\xspace outperforms six automated techniques

and a security-expert auditing service, underscoring its superiority over current

smart contract analysis methods.

DOI

Shihao XiaPennsylvania State UniversityUnited States

## Synthesis of Compact and Expressive Quantum-Circuit Optimizations

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/76/Synthesis-of-Compact-and-Expressive-Quantum-Circuit-Optimizations)
DOI: [10.1145/3839450](https://doi.org/10.1145/3839450)

Today’s quantum devices are noisy, so reducing circuit size is critical for reliable execution. Existing rule-based optimizers often rely on large rule sets that are difficult to manage and still miss long-distance transformations. We present QSymb, a framework for synthesizing compact and expressive quantum-circuit rewrite rules with formal guarantees. We formalize symbolic rewrite rules in which a symbolic gate represents infinitely many subcircuits. We then define canonical symbolic rules of the form $L;S = S;R$ and prove that they constitute a compact generative core from which general symbolic rules can be derived. On top of this formal foundation, given a gate set, QSymb synthesizes (1) a small, non-derivable concrete rule set that is complete up to chosen size and qubit bounds, and (2) a small but expressive canonical symbolic rule set that captures transformations beyond finite or monomial-only patterns. We further present rule anchoring to derive optimization-effective rules from canonical symbolic rules. Together, these results provide both expressiveness and guarantees: soundness of synthesized rules via validation, non-derivability, and bounded completeness. On the IBM-Eagle gate set, QSymb strictly outperforms state-of-the-art rewrite-based optimizers (Qiskit, Guoq, Quartz, TKET, and Queso) in two-qubit-gate reduction on 90%, 67%, 82%, 85%, and 83% of standard quantum algorithm benchmarks, respectively; on Nam gate set, the corresponding rates are 88%, 74%, 81%, 86%, and 82.9%. It achieves final average two-qubit-gate reductions of 27.44% and 29.95%, respectively.

DOI Pre-print

Wei QiangColumbia UniversityUnited States

## Synthesizing Graph Queries from Demonstrations

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/150/Synthesizing-Graph-Queries-from-Demonstrations)
DOI: [10.1145/3839524](https://doi.org/10.1145/3839524)

Writing graph queries is challenging for non-experts due to the complexity of graph data models and the need to identify proper graph patterns. While recent research has advanced query synthesis for relational and document databases, the problem of synthesizing graph queries remains under-explored.

We present a novel approach for synthesizing graph queries from computation demonstrations, where users specify the desired output through expressions over properties of input graphs. Our method addresses the challenge of inferring meaningful graph patterns for matching and efficiently constructing the remaining components of the query. Specifically, we combine graph mining, which identifies candidate patterns across input graphs, with deduction-based pruning, which guides an efficient synthesis of the filtering predicate and return clause. We have implemented our approach in a tool called DMiner and evaluated it on 90 benchmarks. Experimental results show that DMiner successfully synthesizes desired queries for 87 benchmarks, with an average synthesis time of 0.6 seconds per query. This outperforms both enumerative search and LLM baselines. We also conducted a user study, which shows that users can provide demonstrations with modest effort and 87.5% of the provided demonstrations are sufficient for DMiner to synthesize the desired query.

DOI

Xiaoyu LiuSimon Fraser UniversityCanada

## Systematic Design of Separation Logics

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/166/Systematic-Design-of-Separation-Logics)
DOI: [10.1145/3839540](https://doi.org/10.1145/3839540)

Thanks to the locality principle, separation logics support modular, scalable analysis of large codebases by relying on local axioms and frame rules to focus only on the heap fragments required for verification. However, depending on the direction—forward vs. backward—and sense of approximation—over vs. under—of the analysis, designing the corresponding proof systems can require some ingenuity. In his work on the \emph{calculational design} of program logics, Patrick Cousot outlines a methodology for deriving proof systems directly from program semantics using abstract interpretation, covering both correctness and incorrectness analyses. Unfortunately, when applied to heap-manipulating programs, Cousot's calculational approach cannot handle the locality principle, because it does not provide a calculational way to derive frame rules and produces axioms that refer to the global heap. In this paper, we propose a general methodology for systematically deriving local axioms in which the locality principle is embedded by construction. For heap-manipulating primitives, we can derive the minimal required heap and the corresponding pre- and postconditions, complemented by universal frame rules without additional syntactic side conditions. Our method is parametric w.r.t. a set of semantic closure properties that are exploited to design local axioms; it can deal with different memory models; it favors the reuse of many inference rules across over- and under-approximation; and it produces logical systems capable of deriving a broader range of triples w.r.t. existing, cleverly designed, program logics for (in)correctness, ranging from Separation Logic (SL) and Incorrectness Separation Logic (ISL) to Separation Sufficient Incorrectness Logic (SepSIL). Furthermore, we demonstrate the flexibility of our methodology by applying it to design a novel proof system for inferring necessary preconditions with separation logic.

DOI

Roberto BruniUniversity of PisaItaly

## T-REX: Teaching Large Language Models to Reason with Verbalized Execution Semantics

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/78/T-REX-Teaching-Large-Language-Models-to-Reason-with-Verbalized-Execution-Semantics)
DOI: [10.1145/3839452](https://doi.org/10.1145/3839452)

Large language models (LLMs) have shown strong performance in static code tasks like code search, summarization, and generation, but remain limited in dynamic code reasoning, which involves inferring how programs behave during execution without actually running them. This limitation stems from LLMs being trained on static code and lacking the necessary runtime context. In this paper, we present T-REX, a novel teacher-student framework for execution prediction that addresses these limitations by grounding LLM training in actual execution and corresponding execution semantics. T-REX uses a large teacher model (Explainer) to generate fine-grained, stepwise natural language rationales explaining how program state transitions from one statement to another during actual execution. These rationales are used to train a smaller student model (Reasoner) to predict next program states, enabling accurate simulation of program behavior with lower computational cost. Our execution-grounded, rationale-driven training aligns with transition-aware execution semantics at the statement level, enhancing prediction accuracy. Our experiments show that T-REX enables Reasoner to outperform much larger GPT-4o and GPT-4o-mini models across multiple dimensions of runtime behavior prediction, while also aiding in static detection of runtime errors as well as in debugging. Finally, we discuss how T-REX can be generalized to static emulation of any dynamic analysis through such a teacher-student distillation, illustrating with the specific case of dynamic program slicing in Python.

DOI

Yan WangCentral University of Finance and EconomicsChina

## Taming the Hydra: Targeted Control-Flow Transformations for Dynamic Symbolic Execution

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/3/Taming-the-Hydra-Targeted-Control-Flow-Transformations-for-Dynamic-Symbolic-Executio)
DOI: [10.1145/3798202](https://doi.org/10.1145/3798202)

Dynamic Symbolic Execution (DSE) suffers from the path explosion problem when the target program has many conditional branches. The classical approach for managing the path explosion problem is dynamic state merging. Dynamic state merging combines similar symbolic program states to avoid the exponential growth in the number of states during DSE. However, state merging still requires solver invocations at each program branch, even when both paths of the branch are feasible. Moreover, the best path search strategy for DSE may not create the best state merging opportunities. Some drawbacks of state merging can be mitigated by compile-time state merging (i.e., branch elimination by converting control-flow into dataflow). In this paper, we propose a non-semantics-preserving but failure-preserving compiler transformation for removing expensive symbolic branches in a program to improve the scalability of DSE. We have developed a framework for detecting spurious bugs that our transformation can insert. Finally, we show that our transformation can significantly improve the performance of DSE on various benchmark programs and help improve the performance of coverage and bug discovery of large real-world programs.

DOI Authorizer link Pre-print

Charitha SaumyaIntelUnited States

## TensorRocq: Enabling Diagrammatic Reasoning in Rocq

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/158/TensorRocq-Enabling-Diagrammatic-Reasoning-in-Rocq)
DOI: [10.1145/3839532](https://doi.org/10.1145/3839532)

Symmetric monoidal categories (SMCs) are a common framework for reasoning about computation, focusing on the parallel and sequential compositionality of operations. String diagrams are a ubiquitous and powerful tool for reasoning about equations in SMCs, eliding the fine details of compositionality to focus on connectivity. However, when working with SMCs in a proof assistant, the rigid equational structure of composition obscures the essential connective information, leading to longer proofs filled with syntactic manipulation. To address the gap between proof assistants and paper proofs, we have developed verified tools for diagrammatic reasoning in Rocq, including inferring term equivalence and rewriting modulo the deformation of string diagrams. This is achieved by converting between syntactic representations of SMC terms and hypergraphs with interfaces, while preserving a common tensor semantics. We provide tools to develop simple SMC theories from generators and relations, and perform equational reasoning over these systems. Our tactics can also be used in existing verification projects about symmetric monoidal categories that can be treated as tensors.

DOI

Ben CaldwellUniversity of ChicagoUnited States

## Testing Theorems, Fully Automatically

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/79/Testing-Theorems-Fully-Automatically)
DOI: [10.1145/3839453](https://doi.org/10.1145/3839453)

While the ultimate goal of interactive theorem proving is to prove

theorems, it can really help to test them first. Testing theorems,

specifically using property-based testing, helps users identify

incorrect definitions and theorem statements before they waste

time on a proof that could never succeed. Unfortunately, the testing

infrastructure provided by modern theorem provers has yet to reach its full

potential. Even QuickChick, the state-of-the-art property-based testing framework for Rocq,

which offers random generation for data satisfying inductively defined relations,

often requires substantial effort and expertise to be used effectively.

This is in part because this effectiveness is heavily sensitive

to both the order that hypotheses appear within a theorem, and to the order that

inductive constraints appear within the inductive relations involved.

In this paper, we present a novel strategy for testing theorems that is

highly effective, fully automatic, and robust to equivalent formulations of

theorem and definition statements. To do so, we characterize the exponentially large space of possible

QuickChick-style properties and generators as solutions to a constrained

scheduling problem. To find the best property or generator in this space, we estimate effectiveness by introducing a notion of ``density'' for inductive relations, which approximates the tendency for a generator to succeed given arbitrary inputs.

We implement our algorithm on top of the QuickChick framework for

Rocq and evaluate it in a number of case studies from the literature,

demonstrating that our push-button automation is on par with and in some cases even more effective at finding bugs than

expertly handcrafted tests.

DOI

Segev Elazar MittelmanUniversity of MarylandUnited States

## Timeline: Adding the Time Dimension to Spreadsheets

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/128/Timeline-Adding-the-Time-Dimension-to-Spreadsheets)
DOI: [10.1145/3839502](https://doi.org/10.1145/3839502)

Spreadsheets make it easy to express computations over two-dimensional data, but two dimensions are not enough to express rich computations with time such as physics simulations, agent-based models, analyses of financial data, or interactive systems. We present Timeline, a system that adds discrete time to spreadsheets.

The remarkable insight from our work is that a large number of advanced programming language concepts can be directly applied in the context of spreadsheets with time. Timeline draws from dataflow languages to express computations over time, coeffect systems to ensure bounded memory usage, functional reactive programming to support interactivity, grammars of graphics to support composable visualizations, and typed holes for inserting cell references in the formula editor.

In this paper, we provide an overview of the Timeline design and discuss how it adapts the aforementioned programming language innovations for the context of spreadsheets. We formalize the evaluation of spreadsheets with discrete time through a core calculus, describe a coeffect-based static analysis that determines the required number of past values and prove that the optimization is sound. More broadly, this paper shows that established programming language ideas can often be productively used outside of their original domain.

DOI Pre-print

Tomas PetricekCharles UniversityCzechia

## Top-Down = Bottom-Up: Sound and Complete Characterisations of Liveness by Multiparty Global Protocols

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/164/Top-Down-Bottom-Up-Sound-and-Complete-Characterisations-of-Liveness-by-Multiparty-)
DOI: [10.1145/3839538](https://doi.org/10.1145/3839538)

\emph{Multiparty session types} (MPST) are a type discipline for

concurrent and distributed systems, designed to ensure not only type

safety and deadlock-freedom, but also \emph{liveness} of typed

communicating processes. Two main MPST methodologies, top-down and

bottom-up, have been proposed and are integrated into a wide range of

programming languages and tools. The \emph{top-down} strategy starts

by specifying the overall choreography of the protocol (called a

global type), from which a set of local types that satisfy safety and

liveness are generated by endpoint projection (EPP). Once each

participant is type-checked against a generated local type, liveness

of the set of typed processes is automatically ensured \emph{by

construction}. The \emph{bottom-up} strategy directly checks whether

local types inferred from processes satisfy liveness in order to

enforce liveness of processes. Since the top-down strategy depends on

global types and the EPP algorithms, it has often been considered that

the top-down system offers \emph{strictly less typability} than the

bottom-up system. Our paper negates this belief. We prove that, using

the precise subtyping for the subsumption rule, the top-down strategy

offers \emph{exactly the same typability} as the bottom-up system.

More precisely, a multiparty session $M$ is typable and verified to be

live by the bottom-up typing system if and only if $M$ is typable by

the top-down typing system. The key to the proof is the development

of a \emph{principal global type inference algorithm} which builds a

\emph{principal} global type from an arbitrary set of live local

types. We have implemented the global type inference algorithm

together with projection, process type checking and local type

inference algorithms, and built a toolchain for both the top-down and

bottom-up strategies. We evaluated our toolchain with representative

examples from the literature, confirming that the top-down approach is

more efficient than the bottom-up approach.

DOI

Kai PischkeUniversity of OxfordUnited Kingdom

## Towards Concise Binding Semantics of Late-Bound OOP Systems

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/94/Towards-Concise-Binding-Semantics-of-Late-Bound-OOP-Systems)
DOI: [10.1145/3839468](https://doi.org/10.1145/3839468)

Smalltalk and Self are two paradigmatic examples of class-based and prototype-based late-bound object-oriented programming, respectively. Many of their similarities and differences can be grounded in how they bind message names to concrete values, but the details can be subtle and are not available in a concise form. The Id object model abstracts over specific binding semantics, even permitting the flexibility of late-bound message sending \textit{as part} of binding semantics, so it is worth using as a common basis on which to compare them. In this paper, we present the method-binding semantics of Smalltalk and Self as different ``special cases'' within the Id object model.

DOI Pre-print

Joel JakubovicCharles UniversityCzechia

## Tracking Borrows with Regular Expressions

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/147/Tracking-Borrows-with-Regular-Expressions)
DOI: [10.1145/3839521](https://doi.org/10.1145/3839521)

Safe systems languages such as Rust enforce an ownership discipline through types: every value has a unique owner, and the type system tracks borrows—references that provide temporary access to values without transferring their ownership. Borrow checking is a static analysis ensuring that no borrow outlives its owner and that no two mutable borrows are aliases, preventing dangling references and data races at compile time. Move, a smart contract language deployed on Sui and Aptos blockchains, adopts this model but restricts references to structured access paths rooted in local variables, eliminating the need for complex lifetime tracking mechanisms such as lifetime annotations. We present a novel type system for Move's borrow checker in which access paths are tracked by regular expressions. In this model, Brzozowski derivatives make it possible to express the reachability consequences of borrowing operations, Kleene star summarises borrow chains from function calls and loops, and the aliasing check reduces to the decidable regex emptiness. The design of the type system with regular expression-based borrow tracking extends naturally to vectors and enumeration types. The proposed design of a borrow checker has been implemented in the Move bytecode verifier for Sui blockchain, where it superseded the original borrow analyser while maintaining full backwards compatibility. We mechanised the type system in Lean with a machine-checked soundness proof and an executable algorithmic type checker tested against the production Move compiler. Notably, this 39,000-line metatheory was developed with an AI proof assistant in roughly one month, and we report on our experience of conducting this proof effort, which is among the largest AI-assisted PL metatheory mechanisations to date.

DOI

Todd NowackiMysten LabsUnited States

## Transitive, Abstract, and Class Polymorphic Immutability

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/117/Transitive-Abstract-and-Class-Polymorphic-Immutability)
DOI: [10.1145/3839491](https://doi.org/10.1145/3839491)

Distinguished Paper

State mutations can often lead to silent program errors, including broken invariants and security vulnerabilities. Object-oriented languages offer basic mechanisms to prevent mutation; however, enforcing desired guarantees remains challenging. Two such guarantees are transitive immutability, which disallows mutation of all objects reachable from a reference, and abstract immutability, which permits controlled mutation of otherwise immutable objects. Furthermore, introducing readonly references to support subtype polymorphism often complicates the soundness of the type system. The integration of immutability into a class hierarchy introduces challenges, primarily manifesting as duplicated code between mutable and immutable variants.

We present Precise Immutability for Classes and Objects (PICO), a type system that enforces transitive abstract immutability with readonly references. PICO introduces novel viewpoint adaptation rules to achieve transitivity. These rules prevent unsoundness caused by mutable and immutable cross-type aliasing, a long-standing issue for systems combining immutability and assignability. Additionally, PICO formally defines the abstract state, which allows developers to permit mutation for selected parts of the object graph. PICO provides four state-preservation guarantees within a single system by selecting corresponding viewpoint

adaptation rules: abstract-, concrete-, readonly-, and transitive-state preservation. Finally, the system supports safe class mutability polymorphism: one class can express both mutable and immutable uses, avoiding duplicate mutable/immutable class variants while also enabling backward-compatible retrofitting of existing hierarchies.

We formalize PICO and prove its type soundness and four state-preservation guarantees in the Rocq proof assistant. We also implement a type checker for Java using the Checker Framework. We evaluate this implementation on the Java Collections Framework in OpenJDK 17 and other benchmarks, covering approximately 26,000 non-comment lines of code. The results demonstrate that PICO effectively enforces immutability guarantees and can successfully retrofit existing libraries without duplicating code.

DOI

Aosen XiongUniversity of WaterlooCanada

## TwinString: Preserving String Semantics with Off-Heap Data on the JVM

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/129/TwinString-Preserving-String-Semantics-with-Off-Heap-Data-on-the-JVM)
DOI: [10.1145/3839503](https://doi.org/10.1145/3839503)

Strings are the primary mechanism through which Java applications ingest external textual data, including data read from files, databases, network interfaces, and native libraries. In data-intensive applications, such data must either be materialized as heap-allocated java.lang.String objects, incurring allocation, copying, encoding, and garbage-collection costs, or accessed through low-level and unsafe foreign-memory mechanisms that require non-standard string APIs and explicit reasoning about memory management and object lifetimes. Neither option is well suited to high-volume ingestion workloads that require both efficiency and seamless integration with existing Java code. We present TwinString, an alternative representation of java.lang.String that decouples string semantics from the physical placement of its contents. A TwinString stores its data outside the regular Java heap while preserving the standard String type and behavior expected by Java programs and libraries. VM support controls this data and manages its lifetime with garbage collection, allowing foreign textual data to be exposed as ordinary strings without introducing additional custom string types. We implement TwinStrings in GraalVM Native Image and evaluate them across several workloads, including microbenchmarks, text-processing applications over real-world datasets, and data-heavy applications using JDBC and SQLite. The results show that TwinStrings significantly reduce allocation overhead while remaining compatible with the original String API, and reduce P99.9 tail latency by up to 42.2% in realistic library and JDBC workloads by alleviating heap allocation and garbage-collection pressure.

DOI

Júnior LöffUSI LuganoSwitzerland

## Type Inference for Functional and Imperative Dynamic Languages

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/21/Type-Inference-for-Functional-and-Imperative-Dynamic-Languages)
DOI: [10.1145/3798220](https://doi.org/10.1145/3798220)

In this paper, we formalize a type system based on set-theoretic types for dynamic languages that support both functional and imperative programming paradigms. We adapt prior work in the typing of overloaded and generic functions to support an impure lambda-calculus, focusing on imperative features commonly found in dynamic languages such as JavaScript, Python, and Julia. We introduce a general notion of parametric opaque data types using set-theoretic types, enabling precise modeling of mutable data structures while promoting modularity, clarity, and readability. Finally, we compare our approach to existing work and evaluate our prototype implementation on a range of examples.

DOI

Mickaël LaurentCharles UniversityCzechia

## Type, Ability, and Effect Systems: Perspectives on Purity, Semantics, and Expressiveness

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/144/Type-Ability-and-Effect-Systems-Perspectives-on-Purity-Semantics-and-Expressiven)
DOI: [10.1145/3839518](https://doi.org/10.1145/3839518)

Programming benefits from a clear separation between pure, mathematical computation and impure, effectful interaction

with the world. Existing approaches to enforce this separation

include monads, type-and-effect systems, and capability systems.

All share a tension between precision and usability, and

each one has non-obvious strengths and weaknesses.

This paper aims to raise the bar in assessing such systems.

First, we propose a semantic definition of purity,

inspired by contextual equivalence, as a baseline for effect soundness

independent of any specific typing discipline.

Second, we propose that expressiveness should be measured by

the degree of completeness, i.e., how many semantically pure terms

can be typed as pure.

Using this measure, we focus on minimal meaningful effect and

capability systems and show that they are incomparable, i.e.,

neither subsumes the other in terms of expressiveness.

Based on this result, we

propose a synthesis and show that \emph{type, ability, and effect systems}

combine their respective strengths while

avoiding their weaknesses.

As part of our formal model, we provide a logical relation

to facilitate proofs of purity and other

properties for different effect typing disciplines.

DOI

Yuyan BaoAugusta UniversityUnited States

## Type-Directed Discretization of Probabilistic Programs

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/160/Type-Directed-Discretization-of-Probabilistic-Programs)
DOI: [10.1145/3839534](https://doi.org/10.1145/3839534)

We study exact discretization as a semantics-preserving transformation for recursive, higher-order probabilistic programs with continuous distributions. We target programs where continuous values are compared against finitely many constants, so exact inference reduces to a discrete problem. Our central technical contribution is a non-local, type-directed analysis that infers where continuous values can be partitioned into finitely many observationally relevant regions, then rewrites sampling and comparison behavior over those regions. We call this transformation Slice. Because this construction is global and type-directed, correctness requires reasoning beyond the local syntax: we formalize the transformation and prove soundness for boolean queries using a coupling-style logical relations argument over operational semantics. As an application, transformed programs can be executed by discrete engines such as Dice, Roulette, and Storm. Our empirical evaluation shows two complementary strengths of Slice when paired with discrete backends: it enables exact inference for challenging continuous programs that lie beyond the reach of previous exact systems, and, on benchmarks where direct comparison is possible, it is competitive with state-of-the-art exact inference systems for continuous programs.

DOI

Katherine WuCornell UniversityUnited States

## Type-Safe Monotonic Object Evolution

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/52/Type-Safe-Monotonic-Object-Evolution)
DOI: [10.1145/3798252](https://doi.org/10.1145/3798252)

Object evolution is a monotonic approach to typestate and object reclassification, enforcing that objects may gain, but not lose properties, to permit aliasing. We present a formalization and prototype implementation of our new language May, featuring inheritance-based evolution that changes the run-time class of an object to a subclass. To statically guarantee evolution succeeds, we introduce a simple affine permission system for ensuring evolvable references match the run-time type of an object. Furthermore, we demonstrate that our system provides an effective and type-safe way of expressing staged operations and complex initialization procedures.

DOI Pre-print

Alexandra Mirrlees-BlackAustralian National UniversityAustralia

## Uncovering Hidden Memory Costs for Garbage Collection

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/99/Uncovering-Hidden-Memory-Costs-for-Garbage-Collection)
DOI: [10.1145/3839473](https://doi.org/10.1145/3839473)

\emph{Garbage collection} is an essential part of modern managed languages, such as Java, that are used in billions of devices and in a large variety of settings. Multiple \emph{garbage collectors} (GCs) have been developed over the last several decades, in an attempt to optimize across a complex design space that includes memory footprint for GC metadata, thread concurrency with the \emph{mutator} (i.e., the application), performance, and the footprint of stale data. While aggregate runtime metrics have been used to guide modern GC design, it has been difficult to use such metrics to capture the fine-grained performance and energy impact that GC execution has on the memory system.

We develop a novel low-overhead methodology for measuring the cost of GCs, by combining isolated thread monitoring using a combination of real hardware and calibrated cycle-accurate simulation, which allows us to perform fine-grained analysis of modern GC overheads. We use our methodology to make several observations about the overheads of six modern Java GCs on the memory system, including: (1)~the GCs introduce a substantially higher overhead on L3 cache accesses compared to L1 cache accesses at all levels of GC pressure analyzed; (2)~GC loads require more time on average to be serviced, a cost that increases with reduction in GC pressure; (3)~GC accesses generally do not improve application cache hits, as the potential benefits of prefetching application data are counteracted by GC–application interference; and (4)~modern highly-concurrent GCs account for \textit{most} of the useless prefetching due to L2 hardware prefetching triggered by workload execution. Our work highlights the assumed memory system overheads of GC not captured by existing metrics, and aims to encourage future work in optimizing GCs for the memory system.

DOI

Sudhanshu AgarwalUniversity of Illinois at Urbana-ChampaignUnited States

## Understanding Accelerator Compilers via Performance Profiling

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/135/Understanding-Accelerator-Compilers-via-Performance-Profiling)
DOI: [10.1145/3839509](https://doi.org/10.1145/3839509)

Accelerator design languages (ADLs), high-level languages that compile to hardware units, help domain experts quickly design efficient application-specific hardware. ADL compilers optimize datapaths and convert software-like control flow constructs into control paths. Such compilers are necessarily complex and often unpredictable: they must bridge the wide semantic gap between high-level semantics and cycle-level schedules, and they typically rely on advanced heuristics to optimize circuits. The resulting performance can be difficult to control, requiring guesswork to find and resolve performance problems in the generated hardware. We conjecture that ADL compilers will never be perfect: some performance unpredictability is endemic to the problem they solve.

In lieu of compiler perfection, we argue for \emph{compiler understanding tools} that give ADL programmers insight into how the compiler's decisions affect performance. We introduce Petal, a cycle-level profiler for ADLs that compile to the Calyx intermediate language (IL). Petal instruments the Calyx code with probes and then analyzes the trace from a register-transfer-level simulation. It then maps the events in the trace back to high-level control constructs in the Calyx code to determine when each construct was active. Petal processes that information into a trace of \emph{call trees}, each representing active events in a specific cycle and their relationships. Lastly, Petal uses metadata generated by the ADL compiler to construct an ADL-level profile. Using case studies, we demonstrate that Petal's cycle-level profiles can identify performance problems in existing accelerator designs. We show that these insights can also guide developers toward optimizations that the compiler was unable to perform automatically, including a reduction by 46.9% of total cycles for one application.

DOI

Ayaka YorihiroCornell UniversityUnited States

## Understanding and Finding JIT Compiler Performance Bugs

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/45/Understanding-and-Finding-JIT-Compiler-Performance-Bugs)
DOI: [10.1145/3798245](https://doi.org/10.1145/3798245)

Just-in-time (JIT) compilers are key components for many popular

programming languages with managed runtimes (e.g., Java and

JavaScript). JIT compilers perform optimizations and generate native

code at runtime based on dynamic profiling data, to improve the

execution performance of the running application. Like other software

systems, JIT compilers might have software bugs, and prior work has

developed a number of automated techniques for detecting functional

bugs (i.e., generated native code does not semantically match that of

the original code). However, no prior work has targeted JIT compiler

performance bugs, which can cause significant performance degradation

while an application is running. These performance bugs are

challenging to detect due to the complexity and dynamic nature of JIT

compilers. In this paper, we present the first work on demystifying

JIT performance bugs. First, we perform an empirical study across four

popular JIT compilers for Java and JavaScript. Our manual analysis of

191 bug reports uncovers common triggers of performance bugs, patterns

in which these bugs manifest, and their root causes. Second, informed

by these insights, we propose layered differential performance

testing, a lightweight technique to automatically detect JIT compiler

performance bugs, and implement it in a tool called Jittery. We

incorporate practical optimizations into Jittery such as test

prioritization, which reduces testing time by 92.40% without

compromising bug-detection capability, and automatic filtering of

false-positives and duplicates, which substantially reduces manual

inspection effort. Using Jittery, we discovered 12 previously unknown

performance bugs in the Oracle HotSpot and Graal JIT compilers, with

11 confirmed and 6 fixed by developers.

DOI

Zijian YiUniversity of Texas at AustinUnited States

## Validating Optimizing SMT Solvers via Cross-Theory Approximation

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/163/Validating-Optimizing-SMT-Solvers-via-Cross-Theory-Approximation)
DOI: [10.1145/3839537](https://doi.org/10.1145/3839537)

Optimization Modulo Theories (OMT) extends Satisfiability Modulo Theories (SMT) by integrating logical reasoning with numerical optimization to address constrained optimization problems across diverse theories.

Optimizing SMT solvers (also known as OMT solvers), designed to handle such problems, serve as foundational components in numerous applications within programming languages research and practice.

However, despite their widespread adoption, OMT solvers are susceptible to subtle yet critical bugs that can silently mislead downstream applications by providing incorrect optimal solutions, potentially leading to severe consequences.

Validating these solvers poses a fundamental challenge, as obtaining precise ground truth for optimal solutions is inherently difficult, particularly under complex or theory-specific objective functions.

Moreover, existing SMT solver testing techniques are inadequate, as they fail to capture the intricate interplay between satisfiability checking and optimization reasoning in OMT.

To overcome these challenges, we propose cross-theory approximation, a novel validation methodology that leverages the relationships between solution spaces of different logical theories.

The key insight is that an optimal solution produced in one theory should maintain expected relationships when interpreted in another comparable theory's solution space.

By defining these cross-theory consistency properties and comparing optimal solutions obtained through theory-specific transformations, we can detect discrepancies that indicate potential solver bugs.

For instance, an integer-optimal solution should map cleanly into the broader real-arithmetic domain; deviations from this expected relationship signal incorrect optimization behavior.

We implement this methodology in Iris, a practical framework for validating OMT solvers.

When testing on the advanced OMT solvers, including Z3 and OptiMathSAT, Iris uncovers 24 previously unknown bugs, 20 of which were subsequently resolved by developers.

Notably, most of our reported bugs are correctness issues, emphasizing the effectiveness of our approach in enhancing OMT solver reliability.

DOI

Maolin SunNanjing UniversityChina

## Verifying Economic Security of Smart Contracts via Unintended Return

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/101/Verifying-Economic-Security-of-Smart-Contracts-via-Unintended-Return)
DOI: [10.1145/3839475](https://doi.org/10.1145/3839475)

We propose CMod, an economic model for analyzing the economic security of decentralized finance (DeFi) smart contract code. CMod defines the notions of economic value, intended-return conditions, and unintended single-transaction return, and reasons about economic security by proving the absence of unintended single-transaction return.

Based on CMod, we co-design CSol, an automated verification tool for Solidity that reasons about path properties in multi-contract environments via bounded symbolic execution. CSol incorporates three categories of optimizations: CMod-oriented path pruning and inductive verification, proof-goal simplification, and solver acceleration. Our evaluation shows that CMod and CSol can be applied to real-world contract code and characterize economically exploitable vulnerabilities. CSol verifies 245 real-world contracts, identifies 6 live scam contracts, detects 16 of 18 real-world exploits and 92 of 104 audit-stage findings, and exposes one misidentification in an existing tool's benchmark.

DOI

Yi RongColumbia UniversityUnited States

## Verifying Repeat-until-Success Protocols using Automata

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/132/Verifying-Repeat-until-Success-Protocols-using-Automata)
DOI: [10.1145/3839506](https://doi.org/10.1145/3839506)

Repeat-until-success (RUS) protocols implement single-qubit unitaries using measurement, classical control, and unbounded looping. Verifying their functional correctness is challenging due to the combination of probabilistic branching, unbounded looping, and the need to reason about all input states. In this paper, we develop a~fully automated framework for verifying the functional correctness of these protocols. The framework is based on viewing quantum states as \emph{trees} and sets of quantum states as sets of trees, which can be represented using tree automata. The particular automata model that we use are \emph{level-synchronized tree automata} (\lstas), in which nondeterminism is labelled by a~\emph{choice}. Since we can map a~sequence of choices to a~particular tree (and therefore a~quantum state) in the language of an LSTA, we can use the choice-sequence semantics to track input-output correspondence (which input quantum state got transformed into which output quantum state) and enable relational verification. To deal with reasoning about infinitely many quantum states, we prove a three-test theorem, which reduces verifying correctness of RUS protocols to testing correctness on finitely many inputs, enabling automatic invariant

synthesis and decidable verification. We implemented our approach and identified previously unreported bugs in the RUS literature.

DOI

Jyun-Ao LinNational Taipei University of TechnologyTaiwan

## When Do Staging Annotations Preserve Semantics? Mechanizing Typed Semantics-Preserving Multi-stage Programming with Let-Insertion

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/103/When-Do-Staging-Annotations-Preserve-Semantics-Mechanizing-Typed-Semantics-Preservin)
DOI: [10.1145/3839477](https://doi.org/10.1145/3839477)

Distinguished Paper

Multi-stage programming with quotations has long provided a powerful way to generate and manipulate code. By treating code as data, programmers can write multi-stage programs in which earlier stages produce specialized code from inputs available at generation time. Modern typed multi-stage languages (e.g., MetaML, MetaOCaml, Template Haskell, and Scala 3) adopt quotation/splicing constructs while enforcing the well-typedness of generated code. However, manipulating code fragments syntactically can subtly change evaluation order, leading to semantic discrepancies between a staged program and its unstaged counterpart, which is intended to serve as a reference implementation in many cases. The inconsistency complicates reasoning about correctness, and prevents staged code from being a drop-in replacement for its unstaged counterpart.

In this paper, we study the design of multi-stage languages with semantics preservation guarantees. We develop two statically typed two-stage calculi, 𝜆|2| and 𝜆|2|^ref, the latter supporting mutable references in the second stage. Their dynamic semantics model automatic let-insertion, tracked as a control effect in a lightweight type-and-effect system, enabling type-safe and semantics-preserving manipulation of effectful code fragments. We develop binary logical relations to prove strong semantics-preservation theorems: if a well-typed two-stage program t1 evaluates to a value code t2, then t2 is contextually equivalent to the stage-erasure of t1. Our calculi and their mechanized metatheory provide a simple and definitive answer to the question posed by Inoue and Taha of when staging annotations preserve semantics, and lay a foundation for future work on semantics-preserving multi-stage programming.

DOI Pre-print

Jun TanIndependentChina

## When FPGA Meets Dataflow Analysis: An Explorative Step

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/134/When-FPGA-Meets-Dataflow-Analysis-An-Explorative-Step)
DOI: [10.1145/3839508](https://doi.org/10.1145/3839508)

Set-based (a.k.a. bit-vector-based) dataflow analysis is a fundamental building block for many static analysis tasks, and significant effort has been devoted to accelerating it. Existing acceleration approaches address the problem from a software perspective, leveraging various general-purpose computing platforms, such as single- and multi-core CPUs, GPUs, and distributed systems. In contrast, a hardware-centric approach—designing specialized hardware that directly accelerates dataflow analysis—remains unexplored.

Motivated by this gap and out of pure research curiosity, we conduct a preliminary exploration of designing specialized hardware for dataflow analysis using FPGAs, which are highly customizable and well suited for rapidly prototyping domain-specific hardware. As a first step toward hardware-accelerated dataflow analysis, we focus on the widely used intra-procedural dataflow analysis. However, we find that designing specialized hardware even for this setting is already challenging: a straightforward FPGA implementation of the classical worklist algorithm is infeasible, because its space complexity grows superlinearly with procedure size, quickly exhausting the FPGA's limited high-speed on-chip memory when analyzing large procedures.

To address this challenge, we introduce FpgaFlow, a specialized hardware design for dataflow analysis that (1) overcomes the spatial infeasibility challenge by leveraging the distributivity of set-based dataflow analysis to achieve linear spatial scalability, and (2) accelerates analysis through hardware-specific parallelism—pipelining with data forwarding and BRAM partitioning and replication.

We evaluate FpgaFlow on diverse and popular real-world Java projects (averaging 32.5k GitHub stars) using two representative dataflow analyses—live variables and reaching definitions—and compare it against their software implementations in a state-of-the-art Java static analyzer Tai-e. In terms of correctness, FpgaFlow produces exactly the same analysis results as Tai-e, amounting to 75 billion bits. In terms of acceleration, even on a modest Xilinx Zynq-7020 FPGA (55 MHz), FpgaFlow achieves an average speedup of 15.45x for live variables and 12.32x for reaching definitions compared with Tai-e running on a server-grade CPU (2.20 GHz to 3.00 GHz). We hope this work offers useful insights toward future FPGA-accelerated static analysis.

DOI

Fang WeiNanjing UniversityChina

## When Lifetimes Liberate: A Type System for Arenas with Higher-Order Reachability Tracking

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/54/When-Lifetimes-Liberate-A-Type-System-for-Arenas-with-Higher-Order-Reachability-Trac)
DOI: [10.1145/3798254](https://doi.org/10.1145/3798254)

Statically enforcing safe resource management is challenging due to tensions between flexible lifetime disciplines and expressive sharing patterns. Region-based systems offer lexically scoped regions under a stack discipline, wherein resources are managed in bulk. In many such systems, however, resources are second-class and can neither escape their scope nor be freely returned from functions. Ownership and linear type systems, such as Rust, offer first-class, non-lexical lifetimes with robust static guarantees, but rely on invariants that limit higher-order patterns and expressive sharing.

In this work, we propose a type system that uniformly treats all heap-allocated resources under diverse lifetime, granularity, and sharing settings. Our system provides programmers with three allocation modes: (1) fresh allocation for first-class, non-lexical resources; (2) fresh allocation for second-class resources with lexically bounded lifetimes; and (3) coallocation that groups resources by shadow arenas for bulk tracking and deallocation. Regardless of mode, resources are represented uniformly at the type level, supporting generic abstraction and preserving the higher-order parametric nature of the language.

Obtaining static safety in higher-order languages with flexible sharing is nontrivial. To address this, our solution builds on reachability types, and our extension adds the capability to track both individual and grouped resources, enables the expression of cyclic store structures, and allows the selective enforcing of stack lifetime discipline. These mechanisms are formalized in the $\mathsf{A}{<:}^{\vardiamondsuit}$ and ${\left{\mathsf{A}\right}}{<:}^{\vardiamondsuit}$ type systems, which are proven type safe and memory safe in Rocq.

DOI

Siyuan HePurdue UniversityUnited States

## When Specifications Meet Reality: Uncovering API Inconsistencies in Ethereum Infrastructure

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/20/When-Specifications-Meet-Reality-Uncovering-API-Inconsistencies-in-Ethereum-Infrastr)
DOI: [10.1145/3798219](https://doi.org/10.1145/3798219)

The Ethereum ecosystem, which secures over $381 billion in assets, fundamentally relies on client APIs as the sole interface between users and the blockchain. However, these critical APIs suffer from widespread implementation inconsistencies, which can lead to financial discrepancies, degraded user experiences, and threats to network reliability. Despite this criticality, existing testing approaches remain manual and incomplete: they require extensive domain expertise, struggle to keep pace with Ethereum's rapid evolution, and fail to distinguish genuine bugs from acceptable implementation variations. We present APIDiffer, the first specification-guided differential testing framework designed to automatically detect API inconsistencies across Ethereum's diverse client ecosystem. APIDiffer transforms API specifications into comprehensive test suites through two key innovations: (1) specification-guided test input generation that creates both syntactically valid and invalid requests enriched with real-time blockchain data, and (2) specification-aware false positive filtering that leverages large language models to distinguish genuine bugs from acceptable variations. Our evaluation across all 11 major Ethereum clients reveals the pervasiveness of API bugs in production systems. APIDiffer uncovered 72 bugs, with 90.28% already confirmed or fixed by developers, including one critical error in the official specifications themselves. Beyond these raw numbers, APIDiffer achieves up to 89.67% higher code coverage than existing tools and reduces false positive rates by 37.38%. The Ethereum community's response validates our impact: developers have integrated our test cases, expressed interest in adopting our methodology, and escalated one bug to the official Ethereum Project Management meeting. By making APIDiffer open-source, we enable continuous validation of Ethereum client API implementations, thereby strengthening the foundational integrity of the entire Ethereum ecosystem.

DOI

Jie MaBeihang University; Zhongguancun LaboratoryChina

## ZSafe: Proving the Safety of Proprietary Hardware Designs in Zero Knowledge

Source: [official event details](https://2026.splashcon.org/details/oopsla-2026/143/ZSafe-Proving-the-Safety-of-Proprietary-Hardware-Designs-in-Zero-Knowledge)
DOI: [10.1145/3839517](https://doi.org/10.1145/3839517)

Protecting the confidentiality of hardware designs is essential, especially during third-party verification, where proprietary designs must be examined by potentially untrusted verifiers.

Existing approaches, such as obfuscation, watermarking, design encryption, and prior privacy-preserving verification techniques, are either not applicable, rely on trusted third parties, or lack scalable formal guarantees.

We present ZSafe, the first zero-knowledge (ZK) framework to provide formal safety guarantees for proprietary hardware designs. ZSafe enables a designer to prove the safety of confidential hardware to a verifier without revealing the design.

Our approach introduces (i) an encoding scheme for hardware design, and a ZK-friendly constraint system that binds hardware design and its formula representation, (ii) an efficient ZKP protocol for validating logical implication, avoiding the prohibitive overhead of formula translation by using probabilistic checking, and (iii) a shared-structure unsatisfiability proof protocol to handle interrelated verification checks efficiently.

We implement ZSafe and evaluate it on 69 adapted HWMCC’24 hardware verification benchmarks with

up to 300,000 gates. The results demonstrate practical scalability: 90% of instances are proven within an hour.

DOI

Zhaoxiang LiuKansas State UniversityUnited States
