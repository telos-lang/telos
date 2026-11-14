# PLDI 2026: titles and abstracts

Captured 2026-11-14 from the official conference program.

Source: [https://pldi26.sigplan.org/track/pldi-2026-papers](https://pldi26.sigplan.org/track/pldi-2026-papers)

Entries are research-paper program records with a publication DOI and abstract.
Entries: 95.

## &inator: Correct, Precise C-to-Rust Interface Translation

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/27/-inator-Correct-Precise-C-to-Rust-Interface-Translation)
DOI: [10.1145/3808270](https://doi.org/10.1145/3808270)

Automatically translating system software from C to Rust is an appealing but challenging problem, as it requires whole-program reasoning to satisfy Rust’s ownership and borrowing discipline. A key enabling step in whole-program translation is interface translation, which produces Rust declarations for the C program’s top-level declarations (i.e., structs and function signatures), enabling modular and incremental code translation.

This paper introduces correct, precise C-to-Rust interface translation, called &inator. &inator employs a novel constraint-based formulation of semantic equivalence and type correctness including borrow-checking rules to produce a Rust interface that is correct (i.e., the interface admits a semantics-preserving implementation in safe Rust) and precise (i.e., it uses the simplest, least costly types). Our results show &inator produces correct, precise Rust interfaces for real C programs, but support for certain C features and scaling to large programs are challenges left for future work. This work advances the state of the art by being the first correct, precise approach to C-to-Rust interface translation.

DOI Pre-print

Victor ChenOhio State UniversityUnited States

## [TOPLAS] Project Everest: Perspectives from Developing Industrial-Grade High-Assurance Software

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/114/-TOPLAS-Project-Everest-Perspectives-from-Developing-Industrial-Grade-High-Assuranc)
DOI: [10.1145/3805702](https://doi.org/10.1145/3805702)

Project Everest began at Microsoft Research in 2016, aiming to spur research in program verification to produce industrial-grade software. In collaboration with INRIA and Carnegie Mellon University, Project Everest’s goal was to produce drop-in verified replacements of secure communications software used in the HTTPS ecosystem, including TLS, the underlying cryptography, and related subprotocols. Now, almost a decade later, we reflect on the project, sharing both its successes and failures, and look ahead to the next decade of program verification research.

Link to publication DOI

Danel AhmanUniversity of TartuEstonia

## A Categorical Basis for Robust Program Analysis

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/64/A-Categorical-Basis-for-Robust-Program-Analysis)
DOI: [10.1145/3808307](https://doi.org/10.1145/3808307)

Users of program analyses expect that results change predictably in response to changes in their programs, but many analyses do not ensure such robustness. This paper introduces a theoretical framework that provides a unified language to articulate robustness properties. We adopt a categorical view in which programs and their properties form a category, and robust analyses are characterized as structure-preserving functors. A diverse range of robustness properties—e.g., invariance under variable renaming and monotonicity—arise from instantiating the category's arrows accordingly.

Beyond formulating the meaning of robustness, this paper provides methods for achieving it. The first is a general recipe for designing robust analyses, by lifting a sound and robust analysis from a restricted (sub-Turing) model of computation to a sound and robust analysis for general programs. This recipe demystifies the design of several existing loop summarization and termination analyses by showing they are instantiations of this general recipe, and furthermore elucidates their robustness properties. The second is a characterization of a sense in which an algebraic program analysis is robust, provided that it is comprised of robust operators. In particular, we show that such analyses behave predictably under common refactoring patterns, such as variable renaming and loop unrolling.

DOI

Zachary KincaidPrinceton UniversityUnited States

## A Compiler for Fused Relational Operations on Multisets

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/40/A-Compiler-for-Fused-Relational-Operations-on-Multisets)
DOI: [10.1145/3808283](https://doi.org/10.1145/3808283)

We describe a comprehensive compilation approach for relational algebra, centered on an abstract loop-based intermediate representation (IR) that can express fused implementations of relational algebra operators on both sets and multisets. The loops are abstracted away from physical data structures thus making it easier to optimize. We show how to lower relational algebra query plan trees to the IR, including the complex operators that are used in production database systems, such as outer joins, non-equi joins, and differences. We then show how to compile this IR to efficient C++ code that co-iterates over the physical data structures present in relational algebra expressions. Finally, we show that our approach is portable across data structures. Since our approach can fuse across disparate operators, it achieves a 3.8x speedup (0.8–12.1x) compared to Hyper on selected LSQB benchmarks and worst-case optimal triangle queries. Our compiler also generates code of high quality: it has similar sequential performance to Hyper on TPC-H with a 1.0x speedup (0.4–4.3x) and is approaching their parallel performance with a 0.6x speedup (0.2–1.8x).

DOI

James DongStanford UniversityUnited States

## A Deductive System for Contract Satisfaction Proofs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/8/A-Deductive-System-for-Contract-Satisfaction-Proofs)
DOI: [10.1145/3808251](https://doi.org/10.1145/3808251)

Hardware-software contracts are abstract specifications of a CPU's leakage behavior. They enable verifying the security of high-level programs against side-channel attacks without having to explicitly reason about the microarchitectural details of the CPU. Using the abstraction powers of a contract requires proving that the targeted CPU satisfies the contract in the sense that the contract over-approximates the CPU's leakage. Besides pen-and-paper reasoning, proving contract satisfaction has been approached mostly from the model-checking perspective, with approaches based on a (semi-)automated search for the necessary invariants.

As an alternative, this paper explores how such proofs can be conducted in interactive proof assistants. We start by observing that contract satisfaction is an instance of a more general problem we call relative trace equality, and we introduce relative bisimulation as an associated proof technique. Leveraging recent advances in the field of coinductive proofs, we develop a deductive proof system for relative trace equality. Our system is provably sound and complete, and it enables a modular and incremental proof style. It also features several reasoning principles to simplify proofs by exploiting symmetries and transitivity properties. We formalized our deductive system in the Rocq proof assistant and applied it to two challenging contract satisfaction proofs.

DOI Pre-print

Arthur CorrensonCISPA Helmholtz Center for Information SecurityGermany

## A Formally Verified Foundation for Compositional Heterogeneous Coherence

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/107/A-Formally-Verified-Foundation-for-Compositional-Heterogeneous-Coherence)
DOI: [10.1145/3808350](https://doi.org/10.1145/3808350)

Modern processors integrate heterogeneous devices to expose unified shared memory. Yet, the de-facto design pattern used to compose their disparate coherence protocols lacks a formal foundation. This leaves the door open for subtle consistency bugs, in a critical gap between practice and correctness. This paper provides the first formal, machine-checked proof that a de-facto design pattern, which we call the Principle of Synchronous Propagation, is correct. Leveraging a new unifying abstraction for coherence protocols, our central theorem (machine checked in Lean) proves that Synchronous Propagation is sufficient to guarantee the Compound Memory Consistency Model for a wide class of protocols. Our work provides long-needed assurance for current designs and delivers a reusable, compositional framework for verifying future heterogeneous systems.

DOI

An Qi ZhangUniversity of UtahUnited States

## A Hierarchy of Supermartingales for ω-Regular Verification

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/14/A-Hierarchy-of-Supermartingales-for-Regular-Verification)
DOI: [10.1145/3808257](https://doi.org/10.1145/3808257)

We propose new supermartingale-based certificates for verifying almost sure satisfaction of $\omega$-regular properties: (1) \emph{generalised Streett supermartingales} (GSSMs) and their lexicographic extension (LexGSSMs), (2) \emph{distribution-valued Streett supermartingales} (DVSSMs), and (3) \emph{progress-measure supermartingales} (PMSMs) and their lexicographic extension (LexPMSMs). GSSMs, LexGSSMs, and DVSSMs are derived from least-fixed point characterisations of positive recurrence and null recurrence of Markov chains with respect to given Streett conditions; and PMSMs and LexPMSMs are probabilistic extensions of parity progress measures. We study the hierarchy among these certificates and existing certificates, namely Streett supermartingales, by comparing the classes of problems that can be verified by each type of certificates. Notably, we show that our certificates are strictly more powerful than Streett supermartingales. We also prove completeness of GSSMs for positive recurrence and of DVSSMs for null recurrence: DVSSMs are, in theory, the most powerful certificates in the sense that for any Markov chain that almost surely satisfies a given $\omega$-regular property, there exists a DVSSM certifying it. We provide a sound and relatively complete algorithm for synthesising LexPMSMs, the second most powerful certificates in the hierarchy. We have implemented a prototype tool based on this algorithm, and our experiments show that our tool can successfully synthesise certificates for various examples including those that cannot be certified by existing supermartingales.

DOI

Satoshi KuraWaseda UniversityJapan

## A Mechanized Algebra of Verified Data Structures for Optimizing Sparse Tensor Programs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/18/A-Mechanized-Algebra-of-Verified-Data-Structures-for-Optimizing-Sparse-Tensor-Program)
DOI: [10.1145/3808261](https://doi.org/10.1145/3808261)

In this paper, we introduce a verified framework for defining and composing sparse tensor formats. We extend the ATL tensor language and scheduling framework, which formerly could only express dense tensor kernels. We define a levelized abstraction to describe per-dimension tensor formats via their encoding routines, access and iteration functions, and formal properties enforcing soundness of the sparse structures as representations of the original dense tensors. Using this abstraction, we compositionally define format-agnostic, multidimensional compression and decompression functions that are used to express the top-level soundness theorem for these abstract sparse tensor formats. We then use this soundness theorem as an adjoint-pair rewrite theorem to introduce sparse data structures and iteration into a dense tensor kernel via the existing scheduling-rewrite framework of ATL. Overall, we are able to start with a program computing over dense operands and derive a proven semantically equivalent, optimized program computing over sparse structures. We further prove a minimal set of instances of the level-format abstraction, which can be composed and passed as parameters to compression to capture a broad range of canonical, multidimensional tensor-compression formats.

DOI

Amanda LiuMassachusetts Institute of TechnologyUnited States

## Abstract Interpretation with Confidence

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/108/Abstract-Interpretation-with-Confidence)
DOI: [10.1145/3808351](https://doi.org/10.1145/3808351)

Abstract interpretation has served as a foundational framework for static program analysis, enabling the over approximation of program semantics to be sound (i.e., no false negatives) but often at the cost of false alarms due to incompleteness. Although prior efforts to address false alarms have incorporated probabilistic techniques to compute confidence values for alarms, these methods are largely guided by empirical intuitions and lack a theoretical foundation. This paper bridges this gap by proposing a principled framework to quantify the confidence in results produced by a dataflow analysis based on abstract interpretation. Specifically, we define the problem as calculating the probability of the abstract interpreter being locally complete for a sampled program from the distribution of programs consistent with such abstract interpretation. By proposing a compositional denotational semantics $\abrackets{\cdot}$, we derive the distribution of program outputs to compute those confidence probabilities. Moreover, to ensure tractability, we propose another denotational semantics $\abrackets{\cdot}^{lc}$ that under-approximates $\abrackets{\cdot}$. The paper proves both the correctness of the two semantics, and therefore establishes a theoretical foundation for quantifying the precision of static program analysis with probabilities.

DOI

Yuanfeng ShiPeking UniversityChina

## An Efficient Algorithm for Streaming BPE Tokenization

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/87/An-Efficient-Algorithm-for-Streaming-BPE-Tokenization)
DOI: [10.1145/3808330](https://doi.org/10.1145/3808330)

Tokenization is an essential text preprocessing step in almost all large language models (LLMs), and byte-pair encoding (BPE) is a popular tokenization method used by models such as GPT, GPT-2, and RoBERTa. Since LLMs have many applications that require the fast processing of large amounts of data (e.g., real-time document summarization and analysis), offline tokenization algorithms may be unsuitable or at least impose a prohibitive memory cost. In this paper, we study BPE tokenization with a focus on the streaming model. We view BPE tokenization as a sequence-to-sequence transduction and obtain a bound on the delay of a BPE ruleset that enables streaming tokenization. We propose a novel streaming algorithm that uses a small amount of memory (independent of the input text) and has linear time complexity in the length of the input text. Our experimental evaluation shows that our algorithm performs well in comparison to existing BPE tokenizers.

DOI

Konstantinos MamourasRice UniversityUnited States

## Analyzing Bytes: Pre-Disassembly Static Binary Analysis

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/49/Analyzing-Bytes-Pre-Disassembly-Static-Binary-Analysis)
DOI: [10.1145/3808292](https://doi.org/10.1145/3808292)

Binary code analysis plays a central role in numerous applications in software security, performance optimization, reverse engineering, and so on. Existing techniques need to first disassemble binaries into functions in assembly code before an analysis can be performed. However, disassembly and function identification have proven to be major challenges for complex variable-length instruction sets such as the x86. A recent trend has been to use static analysis to improve the accuracy of these tasks. This raises a chicken-and-egg problem: a disassembly is needed for static analysis, but a static analysis is needed for accurate disassembly! We overcome this problem by developing a novel static analysis approach that can operate before committing to a disassembly. Our analysis operates on the output of exhaustive disassembly that considers each possible offset in a binary as an instruction, and constructs what is known as a super-set control-flow graph (CFG). The central technical challenge in analyzing this CFG is that it mixes legitimate instructions with unintended ones, causing analysis results from invalid code paths to pollute legitimate ones. To overcome this challenge, we begin with a key new insight that if we focus on backward analyses, we can ensure accuracy of analysis results at intended instructions even though we have no idea where these intended instructions are! Moreover, our analysis operates in time that is linear in the size of the binary. Specifically, in O(n) total time, it yields analysis results for every one of the n offsets in an n-byte binary. For this task, it is orders of magnitude faster than previous techniques, as the previous techniques typically need to repeat the analysis many times.

DOI

Huan NguyenGoogleUnited States

## Backwards-Compatible Row-Based Exceptions in ML

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/60/Backwards-Compatible-Row-Based-Exceptions-in-ML)
DOI: [10.1145/3808303](https://doi.org/10.1145/3808303)

We introduce a type system that provides strong types for exception tracking in ML-style languages. Our type system employs a rich notion of row polymorphism and subtyping to ensure backwards compatibility, making sure that code without exception tracking continues to work and can be generalized gracefully to support exception tracking. We study the safety and abstraction guarantees of our type system, in particular the role of local exceptions for data abstraction. We formulate these claims using binary logical relations in a novel relational separation logic for exceptions, an independent contribution of this paper. We support a realistic subset of features from ML-style languages, such as extensible variant types, local exceptions, and concurrency. We exercise our type system and logic on a number of challenging examples taken from the OCaml standard library, from one of Jane Street's OCaml libraries, and from Filinski's PhD thesis. All our results are mechanized in the Rocq prover using Iris.

DOI

Simcha van CollemRadboud University NijmegenNetherlands

## Bonsai: Compiling Queries to Pruned Tree Traversals

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/13/Bonsai-Compiling-Queries-to-Pruned-Tree-Traversals)
DOI: [10.1145/3808256](https://doi.org/10.1145/3808256)

Distinguished Paper

Trees can accelerate queries that search or aggregate values over large collections. They achieve this by storing metadata that enables quick pruning (or inclusion) of subtrees when predicates on that metadata can prove that none (or all) of the data in a subtree affect the query result. Existing systems implement this pruning logic manually for each query predicate and data structure. We generalize and mechanize this class of optimization. Our method derives conditions for when subtrees can be pruned (or included wholesale), expressed in terms of the metadata available at each node. We efficiently generate these conditions using symbolic interval analysis, extended with new rules to handle geometric predicates (e.g., intersection, containment). Additionally, our compiler fuses compound queries (e.g., reductions on filters) into a single tree traversal. These techniques enable the automatic derivation of generalized single-index and dual-index tree joins that support a wide class of join predicates beyond standard equality and range predicates. The generated traversals match the behavior of expert-written code that implements query-specific traversals, and can asymptotically outperform the linear scans and nested-loop joins that existing systems fall back to when hand-written cases do not apply.

DOI Pre-print

Alexander J RootStanford UniversityUnited States

## Categorical Semantics of Probabilistic Symbolic Execution

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/100/Categorical-Semantics-of-Probabilistic-Symbolic-Execution)
DOI: [10.1145/3808343](https://doi.org/10.1145/3808343)

Distinguished Paper

Symbolic execution has emerged as a powerful technique for scaling exact probabilistic inference to languages with more expressive features. But, this expressivity comes at a price: probabilistic programming languages based on symbolic execution are difficult to debug, optimize, and prove correct due to the many intricacies inherent to high-performance symbolic execution strategies. We aim to make it easier to work with probabilistic symbolic executors by developing symbolic sets, a new semantic domain that cleanly captures the notion of computation underlying symbolic execution. Just as a symbolic executor replaces ordinary execution with a lifted semantics, symbolic set theory replaces ordinary set theory with a lifted mathematics: the category of symbolic sets is a Grothendieck topos, which allows type theory to be used as a metalanguage for working with symbolic sets and functions. We prove a metatheorem that shows how a large class of definitional interpreters written in the internal language of symbolic sets are automatically correct for their ordinary set-theoretic interpretations. Using this metatheorem, we give the first full correctness argument for a symbolic probabilistic language with higher-order functions, type-directed state merging, pattern matching, and structural recursion.

DOI

John LiNortheastern UniversityUnited States

## Causality and Semantic Separation

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/31/Causality-and-Semantic-Separation)
DOI: [10.1145/3808274](https://doi.org/10.1145/3808274)

The design of scientific experiments deserves its own variation of formal verification to catch cases where scientists made important mistakes, such as forgetting to take confounding variables into account. One of the most fundamental underpinnings of science is \emph{causality}, or what it means for interventions in the world to \emph{cause} other outcomes, as formalized by computer scientists like Judea Pearl. However, these ideas had not previously been made rigorous to the standards of the programming-languages community, where one expects a (syntactic) program analysis to be proved sound with respect to a natural semantics. In the domain of causality, as the relevant ``program analysis,'' we focus on $d$-separation, a classic condition on graphs that can be used to decide when the design of an experiment controls for sufficiently many confounding variables, even though the reason that this condition works is often unintuitive. Our central result (mechanized in Rocq) is that $d$-separation exactly coincides with a novel \emph{semantic} definition inspired by noninterference from the theory of security. This characterization provides a structural semantic foundation for $d$-separation and helps explain why the graph-theoretic condition is correct, independently of probabilistic assumptions.

For each given automated test on the quality of an experiment design, our theorem justifies an associated method for falsifying the world-modeling hypothesis behind the experiment.

DOI Pre-print

Anna ZhangMassachusetts Institute of TechnologyUnited States

## Cerisier: A Program Logic for Attestation in a Capability Machine

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/44/Cerisier-A-Program-Logic-for-Attestation-in-a-Capability-Machine)
DOI: [10.1145/3808287](https://doi.org/10.1145/3808287)

A key feature in trusted computing is attestation, which allows encapsulated components (enclaves) to prove their identity to (local or remote) distrusting components. Reasoning about software that uses the technique requires tracking how trust evolves after successful attestation. This process is security-critical and non-trivial, but no existing formal verification technique supports modular reasoning about attestation of enclaves and their clients, or proving end-to-end properties for systems combining trusted, untrusted and attested code.

We contribute Cerisier, the first program logic for modular reasoning about trusted, untrusted and attested code, fully mechanized in the Iris separation logic and the Rocq Prover. We formalize a recent proposal, CHERI-TrEE, to extend capability machines with enclave primitives, as an extension to the Cerise capability machine and program logic. Our program logic comes with a universal contract for untrusted code, which captures both capability safety and local enclave attestation. Like Cerise, this universal contract is phrased in terms of a logical relation defining capabilities' authority. We demonstrate Cerisier by proving end-to-end properties for three representative applications of trusted computing: secure outsourced computation, mutual attestation and a modeled trusted sensor component.

DOI

June RousseauAarhus UniversityDenmark

## Choose, Don’t Label: Multiple-Choice Query Synthesis for Program Disambiguation

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/36/Choose-Don-t-Label-Multiple-Choice-Query-Synthesis-for-Program-Disambiguation)
DOI: [10.1145/3808279](https://doi.org/10.1145/3808279)

High-level specifications of code are inherently ambiguous, and prior systems have explored interactive techniques to help users clarify their intent and resolve such ambiguities. However, most existing approaches elicit supervision through labeled examples, which are often error-prone and may fail to capture user intent. This paper introduces a new active learning paradigm for program disambiguation based on multiple-choice queries. In this paradigm, the system presents a small set of high-level behaviors as multiple-choice options, and the user simply selects the intended one. Technically, each answer option corresponds to a Hoare triple that characterizes a cluster of semantically similar candidate programs. This formulation enables formal reasoning about the informativeness and interpretability of queries, and supports systematic construction of optimal queries. Building on this insight, we develop a new active learning algorithm and implement it in a tool called Socrates, which automatically synthesizes informative multiple-choice queries for program disambiguation. We evaluate Socrates across four domains spanning both symbolic and neurosymbolic settings and show that it produces intuitive, easy-to-answer queries and achieves efficient convergence. Most importantly, Socrates identifies the intended program more reliably than existing methods, while maintaining competitive runtime performance.

DOI

Celeste BarnabyUniversity of Texas at AustinUnited States

## Cobble: Compiling Block Encodings for Quantum Computational Linear Algebra

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/12/Cobble-Compiling-Block-Encodings-for-Quantum-Computational-Linear-Algebra)
DOI: [10.1145/3808255](https://doi.org/10.1145/3808255)

Distinguished Paper

Quantum algorithms for computational linear algebra promise up to exponential speedups for applications such as simulation and regression, making them prime candidates for hardware realization. But these algorithms execute in a model that cannot efficiently store matrices in memory like a classical algorithm does, instead requiring developers to implement complex expressions for matrix arithmetic in terms of correct and efficient quantum circuits. Among the challenges for the developer is navigating a cost model in which conventional optimizations for linear algebra, such as subexpression reuse, can be inapplicable or unprofitable.

In this work, we present Cobble, a language for programming with quantum computational linear algebra. Cobble enables developers to express and manipulate the quantum representations of matrices, known as block encodings, using high-level notation that automatically compiles to correct quantum circuits. Cobble features analyses that compute the time and space usage of programs, as well as optimizations that reduce overhead and generate efficient circuits using state-of-the-art techniques such as the quantum singular value transformation. We evaluate Cobble on benchmark kernels for simulation, regression, search, and other applications, showing 2.6x-25.4x speedups on these benchmarks compared to the unoptimized baseline.

DOI

Charles YuanUniversity of Wisconsin-MadisonUnited States

## Code-Specify-Test-Debug-Prove: Flexibly Integrating Separation Logic Specification into Conventional Workflows

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/35/Code-Specify-Test-Debug-Prove-Flexibly-Integrating-Separation-Logic-Specification-in)
DOI: [10.1145/3808278](https://doi.org/10.1145/3808278)

We seek to enable more flexible use of rich specifications in a variety of ways that smoothly extend conventional software development practice. We show how a single specification language, based on separation logic to capture the subtle ownership disciplines of systems code, can be used for runtime assertion checking, for property-based testing, and for formal machine-checked proof—and how each of these complements and supports the others. We demonstrate all this on a challenging example: a component of a production hypervisor, running both stand-alone at user level and \emph{in situ} in the hypervisor.

DOI Pre-print

Zain K AamerUniversity of PennsylvaniaUnited States

## Compiling Strassen-like Matrix Multiplication Algorithms to Fast CUDA Kernels

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/24/Compiling-Strassen-like-Matrix-Multiplication-Algorithms-to-Fast-CUDA-Kernels)
DOI: [10.1145/3808267](https://doi.org/10.1145/3808267)

Matrix multiplication is a key operation in scientific computing and machine learning, with GPU libraries like NVIDIA Cutlass and cuBLAS providing optimized implementations of the three nested loop cubic algorithm. While sub-cubic algorithms, like the Strassen algorithm and its variants, are theoretically faster, their recursive structure makes it challenging to implement efficient GPU kernels. This is why existing approaches either do excessive memory accesses or do not effectively overlap memory accesses and computations, leading to sub-optimal performance compared to theoretical expectations.

This paper presents SubCuber, a domain-specific compiler that generates efficient CUDA kernels for

Strassen-like matrix multiplication algorithms. SubCuber contains two novel CUDA kernels that are designed to minimize memory input loads and effectively overlap computation with memory loads. To generate efficient code, SubCuber constructs the dependency graph of a Strassen-like algorithm, selects efficient kernel schedules, and applies fusion strategies tailored to a recursion level, matrix sizes, and GPU. Our evaluation on NVIDIA A100 and H200 GPUs shows that for both single- and half-precision floating point matrix multiplications, SubCuber’s generated code outperforms state-of-the-art CUDA implementations for matrix multiplication and the Strassen algorithm. SubCuber is up to 12% faster for one recursion level and 22% for two recursion levels over Cutlass and cuBLAS, while existing approaches are only up to 8% faster for one-level and 16% faster for two-levels. Furthermore, SubCuber makes matrix multiplication in language models like Phi-4 14B, Qwen-3 32B, and LLaMA-3 405b, up to 16% faster for inference scenarios.

DOI

Abhinav JangdaMicrosoft ResearchUnited States

## Compiling to Recurrent Neurons

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/102/Compiling-to-Recurrent-Neurons)
DOI: [10.1145/3808345](https://doi.org/10.1145/3808345)

Discrete structures are currently second-class in differentiable programming. Since functions over discrete structures lack overt derivatives, differentiable programs do not differentiate through them and limit where they can be used. For example, when programming a neural network, conditionals and iteration cannot be used everywhere; they can break the derivatives necessary for gradient-based learning to work. This limits the class of differentiable algorithms we can directly express, imposing restraints on how we build neural networks and differentiable programs more generally. However, these restraints are not fundamental. Recent work shows conditionals can be first-class, by compiling them into differentiable form as linear neurons. Similarly, this work shows iteration can be first-class—by compiling to linear recurrent neurons. We present a minimal typed, higher-order and linear programming language with iteration called Cajal(N). We prove its programs compile correctly to recurrent neurons, allowing discrete algorithms to be expressed in a differentiable form compatible with gradient-based learning. With our implementation, we conduct two experiments where we link these recurrent neurons against a neural network solving an iterative image transformation task. This determines part of its function prior to learning. As a result, the network learns faster and with greater data-efficiency relative to a neural network programmed without first-class iteration. A key lesson is that recurrent neurons enable a rich interplay between learning and the discrete structures of ordinary programming.

DOI

Joey Velez-GinorioUniversity of PennsylvaniaUnited States

## Contextual Embeddings: Implementing Bound Variables through Instance Resolution

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/26/Contextual-Embeddings-Implementing-Bound-Variables-through-Instance-Resolution)
DOI: [10.1145/3808269](https://doi.org/10.1145/3808269)

Representing bound variables in embedded languages is a challenging problem, often requiring painful trade-offs between expressivity and usability. On the one hand, first-order representations using de Bruijn indices have many nice properties, but quickly become difficult to read and write. On the other hand, higher-order representations can piggy-back on the host language's binders to offer a more ergonomic interface, at a variety of costs depending on the technique. The current state-of-the-art is unembedding, i.e. a translation from the higher-order representation to the first-order and back again to get the best of both worlds. Unfortunately, the fact that this translation is type-safe relies on external metatheoretic arguments, holding unembedding back from its true potential. We solve this problem with a new embedding technique that uses instance resolution to define a context-directed isomorphism between an ergonomic higher-order interface and a first-order representation. Unlike previous techniques, this also applies to embedded languages with modal and substructural (e.g. linear) type systems, making unembedding relevant for modern languages.

DOI Pre-print

Samantha FrohlichUniversity of BristolUnited Kingdom

## Contextual Refinement of Higher-Order Concurrent Probabilistic Programs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/22/Contextual-Refinement-of-Higher-Order-Concurrent-Probabilistic-Programs)
DOI: [10.1145/3808265](https://doi.org/10.1145/3808265)

We present Foxtrot, the first higher-order separation logic for proving contextual refinement of higher-order concurrent probabilistic programs with higher-order local state.

From a high level, Foxtrot inherits various concurrency reasoning principles from standard concurrent separation logic, e.g. invariants and ghost resources, and supports advanced probabilistic reasoning principles for reasoning about complex probability distributions induced by concurrent threads, e.g. tape presampling and induction by error amplification.

The integration of these strong reasoning principles is highly \emph{non-trivial} due to the combination of probability and concurrency in the language and the complexity of the Foxtrot model; the soundness of the logic relies on a version of the axiom of choice within the Iris logic, which is not used in earlier work on Iris-based logics.

We demonstrate the expressiveness of Foxtrot on a wide range of examples, including the adversarial von Neumann coin and the $\mathsf{randombytes_uniform}$ function of the Sodium cryptography software library.

All results have been mechanized in the Rocq proof assistant and the Iris separation logic framework.

DOI

Kwing Hei LiAarhus UniversityDenmark

## CoTenN: Constrained Optimization with Tensor Networks

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/29/CoTenN-Constrained-Optimization-with-Tensor-Networks)
DOI: [10.1145/3808272](https://doi.org/10.1145/3808272)

Simulation of physics problems is one of the most important use cases of quantum computing. For this class of problems, the goal is typically to find the minimum energy state, or the ground state, of a physical system’s Hamiltonian. These problems frequently have constraints, such as symmetry conditions, which must also be satisfied. To solve such problems, researchers in computational physics use quantum-inspired algorithms that execute on classical computers. In particular, tensor network-based eigensolvers such as DMRG have become popular.

However, to use these eigensolvers, the constrained optimization problem must first be encoded as a tensor network that implements a low-rank decomposition of the system’s Hamiltonian and state vector. These tensor network encodings are highly flexible, allowing for variables with ≥ 2 quantum states and supporting efficient constraint encodings that directly constrain the state vector. A critical challenge to developing tensor network-based encodings is that, currently, the encoding process is manual; significant effort is required to identify an efficient encoding for a new physics problem.

In this work, we introduce a quantum constrained optimization problem (QCOP), a general abstraction for describing minimization problems over quantum variables that are subject to hard constraints. We present Masq, the first constraint programming language for QCOPs implementable with tensor networks, and CoTenN, a compiler that automatically maps QCOPs specified with Masq programs to tensor networks. To demonstrate the utility of Masq and CoTenN, we formulate two physics problems in Masq and then use CoTenN to find their ground states.

We find the CoTenN-generated tensor networks generally outperform SOTA problem formulations, providing between 2.05×–53.32× total speedups across runs for QCOPs and yielding up to 2.49 · 10^7× lower truncation errors for otherwise unconstrained problems.

DOI

Ritvik SharmaStanford UniversityUnited States

## Cpp2Rust: Automatic Translation of C++ to Safe Rust

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/23/Cpp2Rust-Automatic-Translation-of-C-to-Safe-Rust)
DOI: [10.1145/3808266](https://doi.org/10.1145/3808266)

About 70% of security vulnerabilities in widely deployed software originate from memory-safety bugs in languages such as C and C++. Despite decades of investment in mitigations, from static analysis and sanitizers to hardware isolation, attackers continue to exploit unsafe memory operations. A promising long-term solution is to migrate existing C++ codebases to memory-safe languages such as Rust, but doing so manually is prohibitively expensive and error-prone.

In this paper, we present Cpp2Rust, the first system capable of translating C++ programs into functionally equivalent and memory-safe Rust code automatically. By trading some performance for security, Cpp2Rust addresses the fundamental mismatch between C++’s unrestricted aliasing and Rust’s ownership model by inserting runtime-enforced ownership and mutability checks, ensuring safety while preserving semantics. To mitigate the performance overhead of dynamic checks, we developed a suite of source-to-source optimizations for Rust code that eliminate redundant ownership operations and recover much of the lost performance.

We evaluate Cpp2Rust on two real-world C++ programs, totaling 13k lines of code: WOFF2, a font compression library, and Brunsli, a JPEG lossless compression library. Cpp2Rust achieves full memory safety with only a 2% performance penalty on WOFF2 compression, while being 6$\times$ slower on Brunsli due to heavy usage of pointer arithmetic. These results demonstrate that automated, semantics-preserving translation from C++ to safe Rust is practical for some safety-critical applications, offering a viable path toward eliminating memory-safety vulnerabilities in legacy systems.

DOI Pre-print

Lucian PopescuINESC-ID; Instituto Superior Técnico - University of LisbonPortugal

## CRIS: The Power of Imagination in Hybrid Verification

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/74/CRIS-The-Power-of-Imagination-in-Hybrid-Verification)
DOI: [10.1145/3808317](https://doi.org/10.1145/3808317)

The CCR framework unifies refinement and separation logic to provide

ownership-based modular reasoning and transitive incremental reasoning

in open settings that involve unverified code. However, when reasoning

about function invocations, the reasoning principles available to

clients remain confined to pre- and postconditions, which struggle to

capture effectful behaviors such as I/O actions or interactions with

arbitrary unverified code. This limitation becomes particularly acute

in \emph{hybrid verification}, where a mixture of different verification

techniques is applied and some code is never formally verified but

instead tested or model-checked.

To overcome this limitation, we introduce \emph{imaginary

specifications}—a novel notion that freely mixes executable code

with ownership assertions—and reasoning principles for their

use. Through key technical developments, we present CRIS (Contextual

Refinement with Imaginary Specifications), a framework that

generalizes CCR with support for imaginary specifications. We

demonstrate CRIS's expressiveness and reasoning power through examples

involving hybrid verification with unverified code exhibiting arbitrary

side effects such as I/O or divergence, with complete

mechanization in Rocq.

DOI

Yonghee KimSeoul National University

## Decoupling Data Layouts from Bounding Volume Hierarchies

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/10/Decoupling-Data-Layouts-from-Bounding-Volume-Hierarchies)
DOI: [10.1145/3808253](https://doi.org/10.1145/3808253)

Bounding volume hierarchies are ubiquitous acceleration structures in graphics, scientific computing, and data analytics. Their performance depends critically on data layout choices that affect cache utilization, memory bandwidth, and vectorization—increasingly dominant factors in modern computing. Yet, in most programming systems, these layout choices are hopelessly entangled with the traversal logic. This entanglement prevents developers from independently optimizing data layouts and algorithms across different contexts, perpetuating a false dichotomy between performance and portability. We introduce Scion, a domain-specific language and compiler for specifying the data layouts of bounding volume hierarchies independent of tree traversal algorithms. We show that Scion can express a broad spectrum of layout optimizations used in high-performance computing while remaining architecture-agnostic. We demonstrate empirically that Pareto-optimal layouts (along performance and memory footprint axes) vary across algorithms, architectures, and workload characteristics. Through systematic design exploration, we also identify a novel ray tracing layout that combines optimization techniques from prior work, achieving Pareto-optimality across diverse architectures and scenes.

DOI

Christophe GyurgyikStanford UniversityUnited States

## Diagramming Program Values by Spatial Refinement

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/32/Diagramming-Program-Values-by-Spatial-Refinement)
DOI: [10.1145/3808275](https://doi.org/10.1145/3808275)

Diagrams enable programmers to reason, debug, and

communicate. However, constructing diagrams for programming language data is

unnecessarily hard. We present a declarative DSL, Spytial,

that captures the essential spatial features of data. We endow Spytial with a

spatial semantics, mapping values to the 2D plane, and prove key

properties. Spytial uses

constraint-solving to make interactive renderings. We show how Spytial can be embedded in three very

different languages: Python, Rust, and Pyret. We present

a novel counterfactual debugging aid for diagramming errors,

combining textual and visual output. We evaluate the language and

system for expressiveness, performance, and diagnostic

quality. Finally, we also show how Spytial can be used to

construct values interactively and visually while preserving

spatial constraints.

DOI

Siddhartha PrasadBrown UniversityUnited States

## Dynamically Checked Deep Immutability in Python

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/109/Dynamically-Checked-Deep-Immutability-in-Python)
DOI: [10.1145/3808352](https://doi.org/10.1145/3808352)

Immutability is common in the programming mainstream: deep immutability is the default in functional languages while imperative languages typically provide opt-in support for shallow immutability, usually enforced through static checking.

Python is a dynamic imperative language where mutability is inherent: not only are most objects mutable, but programs themselves—modules, classes, functions—are represented by mutable objects at run-time, and libraries routinely rely on this mutability. This makes adding immutability to Python a significant challenge.

This paper presents the design and implementation of deep immutability for Python. Our primary motivation is to permit multiple sub-interpreters to directly share object references, which currently requires costly serialisation. Sharing via immutability introduces a soundness challenge, as a violation could corrupt the interpreter's state.

We identify numerous challenges that stem from decades of design decisions that did not anticipate immutability, and show how they can be overcome through two complementary techniques: detachment, which severs run-time links that would cause immutability to propagate too widely, and freezability, which gives objects run-time control over whether and how they may become immutable. Together, these principles form a general design pattern for deep immutability in dynamic languages. We validate our design with an implementation on CPython 3.15 that is backwards-compatible with existing programs and enables direct, zero-copy sharing of immutable objects across sub-interpreters.

DOI

Fridtjof StoldtUppsala UniversitySweden

## Equality Saturation for Quantum Circuit Optimization

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/11/Equality-Saturation-for-Quantum-Circuit-Optimization)
DOI: [10.1145/3808254](https://doi.org/10.1145/3808254)

Optimizing a quantum circuit is hard because it requires exploring a vast space of functionally equivalent circuits, produced by applying local circuit rewrites such as gate cancellation and commutation. Each additional rewrite can exponentially expand the space of equivalent circuits, so existing optimizers can only explore a tiny fraction of this space and often produce suboptimal results. We present \textsc{Quasar}, a new quantum circuit optimizer that can generate a \emph{step-limited optimal} circuit: given a bound on rewrite iterations, it returns the lowest-cost circuit reachable within that bound. To achieve this, \textsc{Quasar} constructs two complementary e-graphs for the quantum circuit's graph and sequence representations. \textsc{Quasar} then infers an atomic rewrite set for application on both e-graphs, which improves optimization performance by orders of magnitude. Finally, \textsc{Quasar} employs a series of new optimization techniques to ensure both soundness and scalability of equality saturation on quantum circuits. Across standard benchmarks, \textsc{Quasar} achieves geometric-mean reductions of 20.2% in 2-qubit gate count, 33.5% in total gate count, and 24.2% in circuit depth, and a 21.4% fidelity improvement over unoptimized circuits, outperforming or matching state-of-the-art rewrite-based optimizers on 75%, 92%, 62%, and 80% of circuits, respectively.

DOI

Ganxiang YangColumbia UniversityUnited States

## EREQ: Regular Expressions with Quantifiers and Incremental Quantifier Elimination

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/106/EREQ-Regular-Expressions-with-Quantifiers-and-Incremental-Quantifier-Elimination)
DOI: [10.1145/3808349](https://doi.org/10.1145/3808349)

Weak monadic second-order logic (wMSO) is a foundational tool for specifying regular properties. Traditional decision procedures for this logic typically translate wMSO formulas into finite automata. Although the logic is decidable, this approach incurs non-elementary complexity in the worst-case. Nearly thirty years ago, the state-of-the-art MONA tool showed that, despite these theoretical limits, wMSO can be decided efficiently in practice through carefully optimized automata constructions. We revisit wMSO from an algebraic perspective by introducing Extended Regular Expressions with Quantifiers (EREQ). Instead of relying on automata determinization, EREQ employs symbolic derivatives to perform incremental quantifier elimination, providing a compositional and symbolic alternative to classical automata-based approaches.

We present a linear-time translation of wMSO into EREQ and a derivative-based decision procedure for EREQ. We prove the correctness of the translation and of the derivative construction in the Lean proof assistant. We implement our approach in Rust and evaluate it on a set of established MONA benchmarks, demonstrating competitive performance with state-of-the-art tools. Our results demonstrate the potential of derivative-based methods, opening new avenues for efficient decision procedures in EREQ.

DOI

Ekaterina ZhuchkoTallinn University of TechnologyEstonia

## Escape with Your Self: Sound and Expressive Bidirectional Typing with Avoidance for Reachability Types

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/92/Escape-with-Your-Self-Sound-and-Expressive-Bidirectional-Typing-with-Avoidance-for-R)
DOI: [10.1145/3808335](https://doi.org/10.1145/3808335)

Reasoning about programs in the presence of mutation and aliasing is

notoriously difficult.

Rust has popularized lifetime-based ownership tracking in systems programming,

but its ``shared XOR mutable'' model is fundamentally at odds with

higher-level functional programming.

Reachability types offer an alternative: they enable safe sharing and

escape of mutable data by tracking which resources each expression can reach.

To track internal reachability within complex object graphs,

reachability types adopt \emph{self-references} that let

components refer to enclosing resources from inside,

just like \texttt{this} pointers in OO languages.

While natural for \emph{declaratively} typing escaping data,

self-references complicate subtyping and furthermore type inference:

variance restricts where self-references may appear, yet useful type

conversions must allow them to vary in controlled ways, which in turn imposes

constraints on inference.

As an undesirable result, prior works require programmers to insert term-level

coercions for even just \emph{avoidance}—avoiding ill-scoped names in types.

With all prior works being declarative,

we investigate \emph{algorithmic} reachability types in this work.

We introduce a refined subtyping relation that permits more flexible usages

of self-references.

We further develop a sound and decidable bidirectional typing algorithm,

implemented and verified in Lean.

The algorithm automatically avoids ill-scoped names in types,

and infers qualifiers via a lightweight unification mechanism.

As a step towards practical reachability programming,

we show that the system is capable of tracking diverse reachability patterns

without explicit coercions in complex Church-encoded datatypes.

DOI

Songlin JiaPurdue UniversityUnited States

## Evolving Abstract Transformers for Gradient-Guided, Adaptable Abstract Interpretation

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/103/Evolving-Abstract-Transformers-for-Gradient-Guided-Adaptable-Abstract-Interpretation)
DOI: [10.1145/3808346](https://doi.org/10.1145/3808346)

Current numerical abstract interpretation relies on fixed, hand-crafted, instruction-specific transformers tailored to each domain, giving rise to three significant limitations. First, extensibility is limited because transformers cannot be reused across domains and new transformers need to be designed for each new domain or operator. Second, precise compositional reasoning over instruction sequences is difficult as transformers are defined only at the instruction level. Third, all downstream tasks are forced to use the same fixed transformer, irrespective of their precision, efficiency, or task-specific requirements. To address these limitations, we propose the Evolving Abstract Transformer, a general transformer that replaces the fixed single-output design of traditional transformers with an adaptable search over a parametric space of sound outputs. This is achieved through two underlying algorithms we develop. First, the Universal Parametric Output Space Encoder (UPOSE) constructs a compact parametric space of sound outputs for any polyhedral numerical domain and any operator in the Quadratic-Bounded Guarded Operators (QGO) class which includes both individual instructions and structured sequences. Next, the Adaptive Gradient Guidance (AGG) algorithm leverages the differentiable structure of the space generated by UPOSE and uses gradient-based updates to efficiently search it according to downstream analysis objectives and available runtime, continually evolving the output as more time is provided. We implement these ideas in the AbsEvolve framework and evaluate their effectiveness across three numerical abstract domains: Zones, Octagons, and Polyhedra. Our results demonstrate that the evolving transformer works across domains and handles diverse instructions and sequences, allowing efficient adaptability in the precision–efficiency tradeoff by adjusting the number of gradient steps in the search, while also reaching the most precise invariants up to 3.2× faster than existing baselines.

DOI Pre-print

Shaurya GomberUniversity of Illinois Urbana-ChampaignUnited States

## Expecto: Extracting Formal Specifications from Natural Language Description for Trustworthy Oracles

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/89/Expecto-Extracting-Formal-Specifications-from-Natural-Language-Description-for-Trust)
DOI: [10.1145/3808332](https://doi.org/10.1145/3808332)

Specification-Driven Development (SDD) has emerged as a promising paradigm in software development. This trend is fueled by recent advances in leveraging large language models (LLMs) to generate code from user intents expressed in natural language. However, the reliance on natural language specifications introduces ambiguity and challenges in ensuring correctness. To address these problems, we present Expecto, a system that automatically extracts trustworthy formal specifications from natural language intents. Expecto employs a neuro-symbolic approach, combining the strengths of LLMs and program synthesis techniques. Our key idea is to adopt a top-down, modular specification synthesis algorithm that breaks down the complex task of specification extraction into manageable units. The specifications are written in a domain-specific language (DSL) designed to succinctly express formal specifications of functional requirements. This modular synthesis with a concise DSL reduces the reasoning complexity for LLMs and enhances the accuracy of the extracted specifications. Our results demonstrate that Expecto significantly improves the accuracy and reliability of extracted specifications compared to a monolithic, purely LLM-based approach. Furthermore, when applied to real-world buggy programs in Defects4J, Expecto successfully generates formal specifications that detect more bugs than the baselines.

DOI

Dongjae LeeKAISTSouth Korea

## Exploiting Sophisticated Static Analysis for Verilog

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/57/Exploiting-Sophisticated-Static-Analysis-for-Verilog)
DOI: [10.1145/3808300](https://doi.org/10.1145/3808300)

Static analysis has profoundly improved software quality over the past decades, evolving from compiler-integrated optimizations and simple linting to sophisticated analyses for bug detection, security, and program understanding. In contrast, static analysis for hardware remains underexploited, resembling the early state of software analysis. Most existing hardware static analyses are confined to compiler optimizations and linting, lacking the sophistication needed to uncover complex design flaws. Furthermore, we observe that many hardware bugs reported in recent literature could have been identified by sophisticated static analyses that account for hardware-specific semantics and data flow; however, such bug detection analyses are absent today. To exploit the untapped potential of sophisticated hardware analysis, we present a series of bug detection analyses for Verilog, the predominant hardware description language (HDL). Moreover, these analyses are built upon our fundamental analyses that capture essential hardware-specific characteristics—such as bit-vector arithmetic, register synchronization, and digital component concurrency—and enable the examination of hardware data and control flows. Together, these analyses form a well-organized analysis suite with a modular design, in which diverse fundamental analyses combine to support bug detection, hardware understanding, and other potential clients. To implement these analyses, we further offer dedicated infrastructure, including a Verilog front end, an intermediate representation (IR) for analysis, and an analysis manager. To validate the utility of our analyses, we applied them to real-world hardware projects. Unlike software, real-world hardware projects tend to contain fewer but harder-to-detect bugs, as they typically undergo extensive simulation and rigorous verification to prevent the prohibitive costs of hardware defects. Despite this, our preliminary experimental results are highly promising: applying these proposed analyses to popular real-world Verilog projects (averaging 1.5K+ GitHub stars) uncovered nine previously unknown bugs, all confirmed by developers; moreover, we successfully identified a total of 18 bugs beyond the capabilities of existing static analyses for Verilog bug detection (i.e., linters). These results underscore the transformative potential of sophisticated static analysis in hardware design. Our analysis suite and infrastructure are also highly reusable: on average, each bug-detection client built on our analysis suite requires about 270 LoC, compared to 5,700 LoC when developed from scratch. By open-sourcing the entire system, involving substantial engineering effort (100K+ LoC), we aim to encourage further innovation and applications of sophisticated static analysis for hardware, hopefully fostering a similarly vibrant ecosystem that software analysis enjoys.

DOI

Qinlin ChenNanjing UniversityChina

## Fast Atomicity Monitoring

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/5/Fast-Atomicity-Monitoring)
DOI: [10.1145/3808248](https://doi.org/10.1145/3808248)

Atomicity is a fundamental abstraction in concurrency, specifying that program behavior can be understood by considering specific code blocks executing atomically. However, atomicity invariants are tricky to maintain while also optimizing for code efficiency, and atomicity violations are a common root cause of many concurrency bugs. To address this problem, several dynamic techniques have been developed for testing whether a program execution adheres to an atomicity specification, most often instantiated as \emph{conflict serializability}. The efficiency of the analysis has been targeted in various papers, with the state-of-the-art algorithms \textsc{RegionTrack} and \textsc{Aerodrome} achieving a time complexity $O(nk^3)$ and $O(nk(k + v + \ell))$, respectively, for a trace $\sigma$ of $n$ events, $k$ threads, $v$ locations, and $\ell$ locks.

In this paper we introduce \textsc{AtomSanitizer}, a new algorithm for testing conflict serializability, with time complexity $O(nk^2)$. \textsc{AtomSanitizer} operates in an efficient streaming style, is theoretically faster than all existing algorithms, and also has a smaller memory footprint. Moreover, \textsc{AtomSanitizer} is the first algorithm designed to incur minimal locking when deployed in a concurrent monitoring setting. Experiments on standard benchmarks indicate that \textsc{AtomSanitizer} is always faster in practice than all existing conflict-serializability testers. Finally, we also implement \textsc{AtomSanitizer} inside the TSAN framework, for monitoring atomicity in real time. Our experiments reveal that \textsc{AtomSanitizer} incurs minimal time and space overhead compared to the data-race detection engine of TSAN, and thus is the first algorithm for conflict serializability demonstrated to be suitable for a runtime monitoring setting.

DOI

Hünkar Can TunçUberNetherlands

## Fixed Parameter Tractable Linearizability Monitoring

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/72/Fixed-Parameter-Tractable-Linearizability-Monitoring)
DOI: [10.1145/3808315](https://doi.org/10.1145/3808315)

We study the linearizability monitoring problem, which asks whether a given concurrent history of a data structure is equivalent to some sequential execution of the same data structure. In general, this problem is $\mathsf{NP}$-hard, even for simple objects such as registers. Recent work has identified tractable cases for restricted classes of histories, notably unambiguous and differentiated histories.

We revisit the tractability boundary from a fine-grained, parameterized perspective. We show that for a broad class of data structures — including stacks, queues, priority queues, and maps—linearizability monitoring is fixed-parameter tractable when parameterized by the number of processes. Concretely, we give an algorithm running in time $O(c^{k} \cdot \mathsf{poly}(n))$, where $n$ is the history size, $k$ is the number of processes, and $c$ is a constant, yielding efficient performance when $k$ is small.

%

Our approach reduces linearizability monitoring to a language reachability problem on graphs, which asks whether a labeled graph admits a path whose label sequence belongs to a fixed language $L$. We identify classes of languages that capture the sequential specifications of the above data structures and show that language reachability is efficiently solvable on the graph structures induced by concurrent histories.

Our results complement prior hardness results and existing tractable subclasses, and provide a unified algorithmic framework. We implement our approach and demonstrate significant runtime improvements over existing algorithms, which exhibit exponential worst-case behavior.

DOI Pre-print

Zheng Han LeeNational University of SingaporeSingapore

## FlexHeap: Dynamic I/O-Aware Heap Resizing for Managed Applications

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/4/FlexHeap-Dynamic-I-O-Aware-Heap-Resizing-for-Managed-Applications)
DOI: [10.1145/3808247](https://doi.org/10.1145/3808247)

Popular JVM-based search and analytics systems, such as Elasticsearch and Spark, rely on the OS page cache (I/O cache) to accelerate storage access. However, dividing memory between the JVM heap and the I/O cache creates a trade-off: enlarging the heap reduces garbage collection (GC) overhead but starves the I/O cache, while shrinking it improves I/O performance but raises GC cost. Existing heap resizing mechanisms ignore I/O and thus fail to address this trade-off, resulting in inefficient memory utilization and degraded performance.

In this paper, we propose FlexHeap, a heap resizing mechanism for Garbage First (G1), the default OpenJDK garbage collector, that dynamically partitions a fixed DRAM budget between the JVM heap and the I/O cache. Between GC intervals, it estimates the CPU time lost to GC and to I/O stalls and repartitions DRAM to reduce their combined cost. FlexHeap relies on three concepts: (1) It makes resizing decisions using G1 collection boundaries. (2) It uses a history-based approach to estimate the cost of GC and I/O stalls for the future intervals. (3) It uses an adaptive resizing step that scales with changes in the combined cost.

We implement FlexHeap in OpenJDK 21’s G1 garbage collector and evaluate it on two widely used systems: the Elasticsearch search engine and the Spark analytic framework. Compared to the G1 heap resizing mechanism, FlexHeap improves performance by an average of 30% in Elasticsearch and by an average of 33% in Spark. It outperforms Vertical G1, a state-of-the-art enhancement to the default G1 heap resizing mechanism, that returns unused memory to the OS eagerly, by 50% on average in throughput, demonstrating that JVM heap resizing needs to consider I/O overhead in search and analytics applications.

DOI

Iacovos G. KolokasisFoundation for Research and Technology Hellas; University of CreteGreece

## Flow-Analysis-Based Closure Optimization

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/19/Flow-Analysis-Based-Closure-Optimization)
DOI: [10.1145/3808262](https://doi.org/10.1145/3808262)

One of the key implementation challenges for higher-order functional languages is managing the representation of first-class function values. The standard approach to this problem is \emph{closure conversion}, which is a compiler transformation that introduces an explicit data structure to represent the environment of a function value. Constructing the closure for a nested function usually involves copying data from the enclosing function's closure. To avoid this copying, one might use linked representations, but that choice makes variable access slow and can introduce space leaks. Shao and Appel developed an effective closure converter that reduces copying and is safe-for-space, but their converter is based on a weak, first-order analysis.

In this paper, we present a new safe-for-space closure converter that uses a higher-order flow analysis to inform closure-representation decisions. We describe how this information can be used to improve two aspects of closure optimization: sharing heap-allocated tuples of variables and spreading variables into argument registers. We have implemented our converter in the Standard ML of New Jersey system and demonstrated that it produces better code on average than the Shao and Appel converter, with significant performance gains for some benchmarks.

DOI Pre-print

John ReppyUniversity of ChicagoUnited States

## Fungible Memories for Automated Technology Mapping and Retargeting

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/51/Fungible-Memories-for-Automated-Technology-Mapping-and-Retargeting)
DOI: [10.1145/3808294](https://doi.org/10.1145/3808294)

During chip development, engineers must target different technologies, such as simulation and various ASIC and FPGA technologies. Conventionally, they split parts of the code (e.g., memories) into separate technology-specialized blocks implementing the same high-level behavior. This leads to brittle code, with multiple but subtly different blocks describing the same semantic behavior, harming verification, agility, and extensibility.

We propose fungible memories, an HDL-level "write once, map anywhere" memory abstraction with rich enough semantics to automatically target all relevant technologies using a single generic interface. We incorporate fungible memories into a compiler called Memo. For designs without a specific technology mapping, we also present a memory decompiler which lifts memories from an existing gate-level design to Memo, enabling automated technology re-targeting, which is a holy grail for digital designers. We present a structure-aware equality saturation technique which scales to netlists with millions of cells and identifies memories that the state of the art cannot. We demonstrate that Memo effectively targets backends across different technology platforms (simulation, ASIC, and FPGA) over a suite of representative designs, including a RISC-V multicore SoC.

DOI

Zachary D. SiscoThe Chinese University of Hong Kong, ShenzhenChina

## GradInf: Gradient Estimation as Probabilistic Inference

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/78/GradInf-Gradient-Estimation-as-Probabilistic-Inference)
DOI: [10.1145/3808321](https://doi.org/10.1145/3808321)

\textit{Gradient estimation}—the task of computing the gradient of the expected value of a probabilistic program—has diverse applications in scientific computing, but is notoriously difficult because of issues such as high-dimensional integration, discrete random choices, and complex stochastic dependencies. This article introduces \textit{gradient inference}, a new approach to developing sound and efficient gradient estimators for probabilistic programs. Gradient inference rests on a formal reduction from a gradient estimation problem to a closely related probabilistic inference problem, whose solution can be differentiated to obtain a gradient estimator. This inference problem is obtained by applying two powerful statistical operations—\textit{coupling} and \textit{factorization}—to the input probabilistic program. Our reduction lets us leverage the rich toolkit of probabilistic inference algorithms to design novel gradient estimators that extend and improve upon existing methods.

We introduce GradInf, a probabilistic programming system that facilitates the sound and automated implementation of gradient inference. GradInf is centered around programmable source-to-source transformations for coupling and factorizing higher-order probabilistic programs, whose soundness is proven in terms of a denotational semantics. Key to our development is the use of information-flow typing to allow random choices in a probabilistic program to be factored out and \emph{partially evaluated}, which improves our ability to deploy sophisticated probabilistic inference algorithms. The resulting system offers practitioners a principled framework for designing gradient estimators. We apply GradInf to several challenging case studies, showing that it can express prominent gradient estimators from the literature and enables the construction of new state-of-the-art estimators that outperform the best existing baselines.

DOI

Gaurav AryaCarnegie Mellon UniversityUnited States

## Hayroll: A Modular Wrapper for Translating C Macros and Conditional Compilation to Rust

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/33/Hayroll-A-Modular-Wrapper-for-Translating-C-Macros-and-Conditional-Compilation-to-Ru)
DOI: [10.1145/3808276](https://doi.org/10.1145/3808276)

Previous C-to-Rust translators run the C preprocessor cpp on their input before translation. This discards configurability, and it loses programmer-defined abstractions expressed as C macros.

We present Hayroll, a modular wrapper that makes C-to-Rust translation preprocessor-aware without modifying the underlying translator. Hayroll consists of two cooperating layers. The conditional compilation translation layer uses symbolic execution to derive activation conditions for each line of the source code. It splits the program into a set of configuration-specific translation tasks that together cover every line of code. These tasks are then passed independently to the macro translation layer. The macro translation layer classifies macros, annotates macro-expanded nodes with tags, and sends the code through the underlying translator. It then reconstructs C macros as Rust functions or macros by retrieving these tags from the translator’s output. Because the layers communicate only through task partitioning and source-code annotations, the underlying translator remains a black box; no invasive changes are required. Our implementation uses C2Rust, but the design is translator-agnostic.

We evaluated Hayroll on CRUST-Bench, LibmCS, and zlib. Hayroll successfully reconstructs most syntactical macros and avoids configuration explosion through symbolic execution. Hayroll's output passes the same tests as the underlying C-to-Rust transpiler. These results show that decoupled preprocessor analysis can restore configurability and abstraction to C-to-Rust translation in a practical and modular way.

Link to publication DOI Pre-print

Haoran PengUniversity of WashingtonUnited States

## Heterogeneous Dynamic Logic: Provability Modulo Program Theories

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/52/Heterogeneous-Dynamic-Logic-Provability-Modulo-Program-Theories)
DOI: [10.1145/3808295](https://doi.org/10.1145/3808295)

Formally specifying, let alone verifying, properties of systems involving multiple programming languages is inherently challenging. We introduce <i>Heterogeneous Dynamic Logic</i> (HDL), a framework for combining reasoning principles from distinct (dynamic) program logics in a modular and compositional way. HDL mirrors the architecture of satisfiability modulo theories (SMT): Individual dynamic logics, along with their calculi, are treated as <i>dynamic theories</i> that can be combined to reason about heterogeneous systems whose components are verified using different program logics. HDL provides two key operations: <i>Lifting</i> extends an individual dynamic theory with new program constructs (e.g., the havoc operation or regular programs) and automatically augments its calculus with sound reasoning principles for the new constructs; and <i>Combination</i> enables cross-language reasoning in a <i>single modality</i> via <i>Heterogeneous Dynamic Theories</i>, facilitating the reuse of existing proof infrastructure. By lifting combined theories with regular programs, we obtain <i>heterogeneous</i> control structures that allow us to reason about intertwined cross-language behavior. We formalize dynamic theories, their lifting and combination, and prove the soundness of all proof rules in Isabelle. We also introduce a proof rule combining deductive DL-based reasoning with reasoning principles from Kleene Algebras with Tests. Furthermore, we prove <i>relative completeness</i> theorems for lifting and combination: Under usual assumptions, reasoning about lifted or combined theories is no harder than reasoning about the constituent dynamic theories and their common first-order structure (i.e., the data theory). We demonstrate HDL's value by verifying an automotive case study where a Java controller (formalized in Java dynamic logic) steers a plant model (formalized in differential dynamic logic).

DOI

Samuel TeuberKITGermany

## Hybrid Path-Sums for Hybrid Quantum Programs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/71/Hybrid-Path-Sums-for-Hybrid-Quantum-Programs)
DOI: [10.1145/3808314](https://doi.org/10.1145/3808314)

As quantum computing becomes an emerging reality, designing efficient quantum programming capabilities is becoming more and more important. Particularly, the debugging and validation of quantum programs is of paramount importance, as these programs are by definition hard to test. Static analysis and formal verification methods for quantum programs started to emerge a few years now, yet they often miss hybrid quantum/classical reasoning facilities with, e.g., generic quantum control, classical control and classical computation instructions. In this paper, we lay out the foundations of a framework for the automated formal verification of (full) hybrid quantum programs featuring both classical and quantum control, measurement and hybrid data structures. In particular, we propose: (1) a novel symbolic representation for describing and manipulating sets of hybrid quantum/classical states called Hybrid Path-Sums (HPS); (2) a set of rewriting rules providing a rich mechanism for simplifying and reasoning on these symbolic hybrid states, and (3) a core assertion language to specify equivalence of hybrid quantum programs, the satisfaction of properties on (parts of) hybrid states, and the extraction of probabilistic statements about the program behavior. We prove the correctness of the novel symbolic representation, of its rewriting system and of the specification system. Finally, we propose a full implementation of this framework as a dedicated symbolic execution engine for hybrid programs. We present an evaluation of a set of representative hybrid case-studies from the literature, showcasing the advantage of our approach and its efficiency compared to state-of-the-art solutions.

DOI

Christopĥe CharetonCEA List - Université Paris-SaclayFrance

## Hyper Separation Logic

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/85/Hyper-Separation-Logic)
DOI: [10.1145/3808328](https://doi.org/10.1145/3808328)

Many important functional and security properties—including non-interference, determinism, and generalized non-interference (GNI)—are hyperproperties, i.e., properties relating multiple executions of a program. Existing separation logics allow one to reason about specific classes of hyperproperties, e.g., $\forall\forall$-hyperproperties such as non-interference and $\exists\exists$-properties such as non-determinism. However, they do not support quantifier alternation, which is for instance needed to express GNI. The only existing logic that can reason about such properties is Hyper Hoare Logic, but it does not support heap-manipulating programs and, thus, is not applicable to common imperative programs.

This paper introduces Hyper Separation Logic (HSL), the first program logic that supports modular reasoning about hyperproperties with arbitrary quantifier alternation over programs that manipulate the heap. HSL generalizes Hyper Hoare Logic with a novel hyper separating conjunction that lifts the standard separating conjunction to sets of states, enabling a generalized frame rule for hyperproperties. We prove HSL sound in Isabelle/HOL and demonstrate its expressiveness for hyperproperties that lie beyond the reach of existing separation logics.

DOI

Trayan GospodinovINSAIT at Sofia University St. Kliment OhridskiBulgaria

## Implementability of Global Distributed Protocols Modulo Network Architectures

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/76/Implementability-of-Global-Distributed-Protocols-Modulo-Network-Architectures)
DOI: [10.1145/3808319](https://doi.org/10.1145/3808319)

Global protocols specify distributed, message-passing protocols from a birds-eye view, and are used as a specification for synthesizing local implementations. Implementability asks whether a given global protocol admits a distributed implementation.

We present the first comprehensive investigation of global protocol implementability modulo network architectures.

We propose a set of network-parametric Coherence Conditions, and exhibit sufficient assumptions under which it precisely characterizes implementability.

We further reduce these assumptions to a minimal set of operational axioms describing insert and remove behavior of individual message buffers.

Our reduction immediately establishes that five commonly studied asynchronous network architectures, namely peer-to-peer FIFO, mailbox, senderbox, monobox and bag, are instances of our network-parametric result.

We use our characterization to derive optimal complexity results for implementability modulo networks, relationships between classes of implementable global protocols, and symbolic algorithms for deciding implementability modulo networks.

We implement the latter in the first network-parametric tool Sprout(A), and show that it achieves network generality without sacrificing performance and modularity.

DOI

Elaine LiNew York UniversityUnited States

## Improving Equality Saturation for EDA via Semantic E-Graphs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/56/Improving-Equality-Saturation-for-EDA-via-Semantic-E-Graphs)
DOI: [10.1145/3808299](https://doi.org/10.1145/3808299)

Equality saturation (eqsat) is a program optimization technique that uses syntax-based term rewriting to simultaneously explore many possible optimizations of a program, storing equivalent programs efficiently in a data structure called an e-graph. By exploring optimizations simultaneously, eqsat mitigates the phase ordering problem, where the order of optimizations significantly affects quality of results. Eqsat is especially promising for Electronics Design Automation (EDA), whose tools suffer from phase ordering. Previous eqsat-for-EDA efforts have focused on single tool stages; while they demonstrate significant benefits within a stage, they do not address phase ordering between stages. When we investigated the reason for their limited scope, we found that previous works struggle to implement an efficient hardware representation useful in both high-level (e.g. arithmetic optimization) and low-level (e.g. logic synthesis) tasks. The root issue is that such a representation must maintain equivalences between the high- and low-level portions of the language. While these equalities are conceptually simple—e.g., two high-level bitvectors are equal if they contain the same low-level bits—maintaining them using syntax-based rewrites alone proves inefficient in modern eqsat engines. In response, this paper makes two contributions. First, we introduce semantic e-graphs, an enhancement to e-graphs that improves performance of a narrow but highly useful class of semantics-based equalities. Second, we present Nextmap, a new eqsat-based hardware optimization engine whose representation uses semantic e-graphs to efficiently bridge high- and low-level hardware expressions. As a result, Nextmap simultaneously runs more EDA stages than previous eqsat-based works, more effectively mitigating phase ordering and reaching previously inaccessible optimizations. Compared with open-source and commercial tools, Nextmap provides competitive quality of results on a range of designs.

DOI

Sijie KongUniversity of California at Santa BarbaraUnited States

## Incremental Computation for Efficient Programmable Inference in Probabilistic Programs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/73/Incremental-Computation-for-Efficient-Programmable-Inference-in-Probabilistic-Program)
DOI: [10.1145/3808316](https://doi.org/10.1145/3808316)

Inference in probabilistic programs generally requires evaluating many possible program executions to find those of high posterior density. To scale inference to large datasets, it is crucial that expensive intermediate results are shared across these many evaluations, rather than recomputed from scratch. This paper presents a new approach to realizing this sharing, based on incremental computation, a technique for efficiently recomputing (deterministic) program outputs when program inputs change. First, we show how expressive probabilistic programs can be compiled to deterministic ones that compute their density functions. Then, building on the incremental λ-calculus, we develop a general technique for compositionally incrementalizing expressive functional programs, and apply it to these densities. The resulting incremental densities can be used to accelerate a broad range of Monte Carlo inference algorithms, including for non-parametric models not well supported by existing systems. Furthermore, our decomposition of incremental density computation into separate density and incrementalization steps allows for modular reasoning about correctness—a key pain point in existing systems, where ad-hoc incrementalization features are a known source of soundness bugs. We develop denotational logical relations arguments for the correctness of each step independently, and implement the approach in a Julia prototype, finding that it leads to asymptotic runtime improvements in the size of the dataset on a range of models and inference algorithms.

DOI

Fabian ZaiserMassachusetts Institute of TechnologyUnited States

## Intrinsically Correct Algorithms and Recursive Coalgebras

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/66/Intrinsically-Correct-Algorithms-and-Recursive-Coalgebras)
DOI: [10.1145/3808309](https://doi.org/10.1145/3808309)

Recursive coalgebras provide an elegant categorical tool for modelling recursive algorithms and analysing their termination and correctness. By considering coalgebras over categories of suitably indexed families, the correctness of the corresponding algorithms follows \emph{intrinsically} just from the type of the computed maps. However, proving recursivity of the underlying coalgebras is non-trivial, and proofs are typically ad hoc. This layer of complexity impedes the formalization of coalgebraically defined recursive algorithms in proof assistants. We introduce a framework for constructing coalgebras which are \emph{intrinsically} recursive in the sense that the type of the coalgebra guarantees recursivity from the outset. Our approach is based on the novel concept of a \emph{well-founded functor} on a category of families indexed by a well-founded relation. We show as our main result that every coalgebra for a well-founded functor is recursive, and demonstrate that well-known techniques for proving recursivity and termination such as ranking functions are subsumed by this abstract setup. We present a number of case studies, including Quicksort, the Euclidian algorithm, and CYK parsing. Both the main theoretical result and selected case studies have been formalized in Cubical Agda.

DOI Pre-print

Cass AlexandruRPTU Kaiserslautern-Landau & Radboud University NijmegenGermany

## Iris-WasmFX: Modular Reasoning for Wasm Stack Switching

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/28/Iris-WasmFX-Modular-Reasoning-for-Wasm-Stack-Switching)
DOI: [10.1145/3808271](https://doi.org/10.1145/3808271)

WasmFX is a proposed extension of Wasm, a low-level portable bytecode, with primitives for explicitly manipulating execution stacks as continuations. By exposing an interface of effect handlers, WasmFX enables non-local control flow features to be compiled in a modular way: one handcrafts a library that directly implements such features in WasmFX, and compilation then merely calls into the library. Alas, code involving non-local control flow is notoriously challenging, and so this proposal raises the questions of the soundness of the language extension, and of the correctness of such handcrafted libraries. In this paper, we first describe WasmFXCert, a mechanisation of WasmFX in Rocq, and prove the expected type soundness result. We then develop Iris-WasmFX, a program logic to reason about Wasm programs that use effect handlers, and illustrate its application to two key use cases of effect handlers: a coroutine library, and a generator. Together, these validate the design of WasmFX, and provide a modular framework for verifying future effect-based libraries.

DOI

Maxime LegoupilNanyang Technological UniversitySingapore

## Kuiper: Correct and Efficient GPU Programming with Dependent Types and Separation Logic

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/37/Kuiper-Correct-and-Efficient-GPU-Programming-with-Dependent-Types-and-Separation-Log)
DOI: [10.1145/3808280](https://doi.org/10.1145/3808280)

We introduce Kuiper, a language for safe and verified efficient CPU/GPU programming embedded as an

extensible library within the F* dependently typed language. We rely on F*’s support for dependent types and its

associated Pulse concurrent separation logic to develop a program logic in which to prove CPU/GPU programs

safe, data-race free, and functionally correct. Our model of the GPU includes several intricacies, including the

memory hierarchy, kernel launches, and synchronization within a single comprehensive framework. To do so,

we extend the Pulse program logic with a novel notion of located resources and a new connective to structure

reasoning about massively parallel programs, and present new proof rules to lift the per-thread view of GPU

kernels to an end-to-end correctness specification.

We have used Kuiper to program and prove correct a variety of GPU kernels, including full functional

correctness proofs of an optimized matrix multiplication using two levels of block tiling and tensor cores. In

doing so, we have developed a range of libraries to enable programs and proofs at a high level of abstraction

but without imposing any runtime overhead. These allow Kuiper programs to be polymorphic (over types,

operations, memory layout, and more) and compile to efficient, specialized CUDA code, while enabling a

novel form of verified auto-tuning. Our experimental evaluation confirms that Kuiper programs match the

performance of their handwritten CUDA counterparts and are competitive with closed source, state-of-the-art

kernels in cuBLAS.

DOI Pre-print

Guido MartínezMicrosoft ResearchUnited States

## Let It Flow: A Formally Verified Compilation Framework for Asynchronous Dataflow

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/20/Let-It-Flow-A-Formally-Verified-Compilation-Framework-for-Asynchronous-Dataflow)
DOI: [10.1145/3808263](https://doi.org/10.1145/3808263)

Dataflow architectures have gained renewed interest due to their balance between energy efficiency and performance. In (spatial) dataflow architectures, a program is represented as a set of entirely distributed and dynamically scheduled dataflow operators that communicate through asynchronous channels, which greatly improves data locality and parallelism. However, compiling to dataflow architectures remains an error-prone process, due to the difficulty of maintaining determinacy while enabling pipelining. Determinacy means that the result of a dataflow program is deterministic and independent of the schedule of operator execution, and pipelining is an important optimization in spatial dataflow that enables parallelism across loop iterations.

In this work, we present Wavelet, the first effort to formally verify a compiler for asynchronous dataflow. We use a mix of techniques to achieve this goal. Our frontend uses a novel capability type system with fences to synchronize conflicting memory accesses and enable pipelining. We then verify a Lean formalization of two core compiler passes that translate elaborated programs from the type checker to dataflow graphs, proving important properties of forward simulation and determinacy. Notably, our formalization semantically propagates the soundness guarantees of the frontend type system, ensuring modularity between simulation and determinacy proofs. In our evaluation, we show that dataflow graphs compiled by Wavelet have comparable quality to those produced by unverified dataflow compilers from RipTide and LLVM CIRCT.

DOI

Zhengyao LinCarnegie Mellon UniversityUnited States

## MatchBox: A Semantic Foundation for Data Plane Portability

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/34/MatchBox-A-Semantic-Foundation-for-Data-Plane-Portability)
DOI: [10.1145/3808277](https://doi.org/10.1145/3808277)

Distinguished Paper

Match-action tables are the core abstraction underlying network packet-processing systems, from fixed-function switches to eBPF-based software dataplanes. However, their concrete syntax and semantics vary widely across programming environments, reflecting differences in hardware generations, engineering practices, and vendor design choices. This syntactic and semantic variation renders portability of match-action tables across environments a persistent challenge. This paper presents \textsc{MatchBox}, a system for translating match-action tables across heterogeneous environments. At its core is the \emph{Match Algebra}, a compositional formalism for concisely and declaratively expressing transformations on match-action tables. To ensure unambiguous semantics, \textsc{MatchBox} introduces a static type system based on \emph{guarded functional dependencies (GFDs)} that guarantees that every well-typed Match Algebra expression denotes a well-defined function. From such specifications, the \textsc{MatchBox} compiler efficiently computes compact target tables that are semantically faithful. Across case studies in programmable switches, multi-cloud firewalls, and eBPF systems, \textsc{MatchBox} enables concise, declarative portability specifications and realizes them as compact target tables.

DOI

Eric Hayden CampbellUniversity of Texas at AustinUnited States

## Modular GPU Programming with Typed Perspectives

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/47/Modular-GPU-Programming-with-Typed-Perspectives)
DOI: [10.1145/3808290](https://doi.org/10.1145/3808290)

Distinguished Paper

To achieve peak performance on modern GPUs, one must balance two frames of mind: issuing instructions to individual threads to control their behavior, while simultaneously tracking the convergence of many threads acting in concert to perform collective operations like Tensor Core instructions. The tension between these two mindsets makes modular programming error prone. Functions that encapsulate collective operations, despite being called per-thread, must be executed cooperatively by groups of threads.

In this work, we introduce Prism, a new GPU language that restores modularity while still giving programmers the low-level control over collective operations necessary for high performance. Our core idea is typed perspectives, which materialize, at the type level, the granularity at which the programmer is controlling the behavior of threads. We describe the design of Prism, implement a compiler for it, and lay its theoretical foundations in a core calculus called Bundl. We implement state-of-the-art GPU kernels in Prism and find that it offers programmers the safety guarantees needed to confidently write modular code without sacrificing performance.

DOI

Manya BansalMassachusetts Institute of TechnologyUnited States

## Modular Verification of Differential Privacy in Probabilistic Higher-Order Separation Logic

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/68/Modular-Verification-of-Differential-Privacy-in-Probabilistic-Higher-Order-Separation)
DOI: [10.1145/3808311](https://doi.org/10.1145/3808311)

Differential privacy is the standard method for privacy-preserving data analysis. The importance of having strong guarantees on the reliability of implementations of differentially private algorithms is widely recognized and has sparked fruitful research on formal methods. However, the design patterns and language features used in modern DP libraries as well as the classes of guarantees that the library designers wish to establish often fall outside of the scope of previous verification approaches.

We introduce a program logic suitable for verifying differentially private implementations written in complex, general-purpose programming languages. Our logic has first-class support for reasoning about privacy budgets as a separation logic resource. The expressiveness of the logic and the target language allow our approach to handle common programming patterns used in the implementation of libraries for differential privacy, such as privacy filters and caching. While previous work has focused on developing guarantees for programs written in domain-specific languages or for privacy mechanisms in isolation, our logic can reason modularly about primitives, higher-order combinators, and interactive algorithms.

We demonstrate the applicability of our approach by implementing a verified library of differential privacy mechanisms, including an online version of the Sparse Vector Technique, as well as a privacy filter inspired by the popular Python library OpenDP, which crucially relies on our ability to handle the combination of randomization, local state, and higher-order functions. We demonstrate that our specifications are general and reusable by instantiating them to verify clients of our library. All of our results have been foundationally verified in the Rocq Prover.

Link to publication DOI Pre-print

Philipp G. HaselwarterAarhus UniversityDenmark

## Navigating AND–OR Graph Modifications to Debug Failing Proof Search

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/101/Navigating-AND-OR-Graph-Modifications-to-Debug-Failing-Proof-Search)
DOI: [10.1145/3808344](https://doi.org/10.1145/3808344)

Proof search powers our most advanced programming tools, from type systems, to search tactics for interactive theorem provers, to Datalog-backed program analyses. Although proof search tooling is powerful and now pervasive, \emph{debugging} it is hard, even for experts. When proof search cannot prove the goal, the programmer's best source of information is a massive AND–OR graph representing the tool's internal state during the proof search process. The difficulty of understanding and debugging this vast trace of internal state locks programmers out of exactly the high-assurance automated reasoning tools we want them to adopt.

We propose a new formulation of proof search debugging, which: (i)~views AND–OR graphs as a partial representations of the underlying proof system, (ii)~treats debugging as a process of applying modifications to this proof system, and (iii)~uses a debugging tool to solicit these modifications until the resulting proof system proves the original goal. This approach unifies decades of ad-hoc strategies in a single general-purpose framework and is applicable to the diverse range of programming tools that use proof search. Our framework can express existing ``why-not'' debugging strategies as well as new strategies, and we evaluate such strategies on 284 AND–OR graphs. We find that a strategy that enforces a property called \textsc{Strong Soundness} reduces the number of decisions by 1.4$\times$–3.2$\times$ compared to an unsound baseline, and a new property we call \textsc{Strong Completeness Modulo Observability} enables pruning to further reduce decisions by 1.0$\times$–2.8$\times$ for an overall reduction of 2.0$\times$–3.8$\times$.

DOI Pre-print

Justin LubinUniversity of California at BerkeleyUnited States

## Neptune: Advanced ML Operator Fusion for Locality and Parallelism on GPUs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/55/Neptune-Advanced-ML-Operator-Fusion-for-Locality-and-Parallelism-on-GPUs)
DOI: [10.1145/3808298](https://doi.org/10.1145/3808298)

Operator fusion has become a key optimization for deep learning,

which combines multiple deep learning operators to improve data reuse and reduce global

memory transfers.

However, existing tensor compilers struggle to fuse complex reduction computations

involving loop-carried dependencies, such as attention mechanisms.

This paper introduces Neptune, a tensor compiler for advanced operator fusion for

sequences of reduction operators.

Neptune presents a new approach for advanced operator fusion, which intentionally

breaks some existing dependencies and compensates by constructing algebraic correction expressions

that allow the kernel to produce the correct result. Applying Neptune’s advanced operator fusion to a plain attention operator generates operators

equivalent to FlashAttention and FlashDecoding.

On ten attention-based benchmarks, Neptune, starting from a plain attention code

and a high-level scheduling template, outperforms existing compilers

like Triton, TVM, and FlexAttention, including Triton-based implementations of FlashAttention.

Across four different GPU architectures from NVIDIA and AMD,

Neptune-generated kernels have an average speedup of 1.35$\times$ over the next best alternative,

with up to $2.65 \times$ speedup on Nvidia GPUs and up to $3.32 \times$ on AMD GPUs,

demonstrating its effectiveness for deep learning workloads.

DOI

Yifan ZhaoUniversity of Illinois Urbana-ChampaignUnited States

## Optimal Predicate Pushdown Synthesis

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/69/Optimal-Predicate-Pushdown-Synthesis)
DOI: [10.1145/3808312](https://doi.org/10.1145/3808312)

Predicate pushdown is a long-standing performance optimization that filters data as early as possible in a computational workflow. In modern data pipelines, this transformation is especially important because much of the computation occurs inside \emph{user-defined functions (UDFs)} written in general-purpose languages such as Python and Scala. These UDFs capture rich domain logic and complex aggregations and are among the most expensive operations in a pipeline. Moving filters ahead of such UDFs can yield substantial performance gains, but doing so requires \emph{semantic} reasoning. This paper introduces a general semantic foundation for predicate pushdown over stateful fold-based computations.

We view pushdown as a correspondence between two programs that process different subsets of input data, with correctness witnessed by a \emph{bisimulation invariant} relating their internal states. Building on this foundation, we develop a sound and relatively complete framework for verification, alongside a synthesis algorithm that automatically constructs \emph{optimal pushdown decompositions} by finding the strongest admissible pre-filters and weakest residual post-filters. We implement this approach in a tool called Pusharoo and evaluate it on 150 real-world pandas and Spark data-processing pipelines. Our evaluation shows that Pusharoo is significantly more expressive than prior work, producing optimal pushdown transformations with a median synthesis time of 1.6 seconds per benchmark. Furthermore, our experiments demonstrate that the discovered pushdown optimizations speed up end-to-end execution by an average of 2.4$\times$ and up to two orders of magnitude.

DOI

Robert ZhangUniversity of Texas at AustinUnited States

## Optimism in Equality Saturation

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/59/Optimism-in-Equality-Saturation)
DOI: [10.1145/3808302](https://doi.org/10.1145/3808302)

Equality saturation is a program optimization technique based on non-destructive rewriting and a form of abstract interpretation called e-class analysis. Existing e-class analyses are pessimistic and therefore typically imprecise when analyzing cyclic programs, such as those in SSA form. We show that a straightforward optimistic variant of e-class analysis can result in unsoundness, due to a subtlety in how e-graphs represent programs. We propose an abstract interpretation algorithm that circumvents this issue and can optimistically analyze e-graphs during equality saturation. This results in a unified algorithm for optimistic analysis and non-destructive rewriting. We implement a prototype abstract interpreter and equality saturation tool for SSA programs. Our tool exhibits precision improvements over pure abstract interpretation (without rewriting) and pessimistic e-class analysis on example programs. Additionally, its performance is comparable to existing abstract interpretation and e-class analysis techniques.

DOI Pre-print

Russel ArboreUniversity of California at BerkeleyUnited States

## Pantomime: Constructive Leakage Proofs via Simulation

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/97/Pantomime-Constructive-Leakage-Proofs-via-Simulation)
DOI: [10.1145/3808340](https://doi.org/10.1145/3808340)

Tools for verifying leakage descriptions of hardware aim to ensure that a given hardware design doesn’t leak secrets via its microarchitecture, when executing programs with appropriate countermeasures.

However, existing techniques for proving correctness of leakage descriptions are based on non-constructive proofs via non-interference. As a result, they often rely on expensive solvers that offer little help when verification fails or require handwritten invariants, which are difficult to come up with and even harder to debug.

In this paper, we present a new approach to leakage verification which we call simulation-based leakage

proofs. To show that a leakage description correctly captures a hardware design using a simulation-based proof, the user constructs a simulator—another hardware design that must faithfully replicate all attacker-observable behavior from explicitly leaked secrets. Simulation-based proofs therefore offer a constructive alternative to classic non-interference proofs, exposing a proof object—the simulator, witnessing the correctness claim. As simulators are just programs, we can write, execute and debug them like any other program, making them easy to use. We also show that they can be checked locally, which makes proof checking fast.

We implement simulation-based leakage proofs in Pantomime, a tool that supports writing processors and their leakage proofs in Haskell; we report on using Pantomime to write and verify AIMCore, a 5-stage in-order processor, its leakage description, and simulator, as well as a side-channel hardened version of the core. We show that Pantomime verifies them efficiently (it checks AIMCore in under 40s), and use AIMCore’s leakage description to check for leakages in crypto libraries which uncovered two new vulnerabilities in wolfSSL that have both been assigned CVE’s.

DOI

Robin WebbersVrije Universiteit AmsterdamNetherlands

## Parameterized Algorithms and Complexity for Function Merging with Branch Reordering

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/39/Parameterized-Algorithms-and-Complexity-for-Function-Merging-with-Branch-Reordering)
DOI: [10.1145/3808282](https://doi.org/10.1145/3808282)

Binary size reduction is an increasingly important optimization objective for compilers, especially in the context of mobile applications and resource-constrained embedded devices. In such domains, binary size often takes precedence over compilation time. One emerging technique that has been shown effective is function merging, where multiple similar functions are merged into one, thereby eliminating redundancy. The state-of-the-art approach to perform the merging, due to Rocha et al. [CGO 2019, PLDI 2020], is based on sequence alignment, where functions are viewed as linear sequences of instructions that are then matched in a way maximizing their alignment.

In this paper, we consider a significantly generalized formulation of the problem by allowing reordering of branches within each function, subsequently allowing for more flexible matching and better merging. We show that this makes the problem NP-hard, and thus we study it through the lens of parameterized algorithms and complexity, where we identify certain parameters of the input that govern its complexity. We look at two natural parameters: the branching factor and nesting depth of input functions.

Concretely, our input consists of two functions F_1, F_2 where each F_i has size n_i, branching factor b_i, and nesting depth d_i. Our task is to reorder the branches of F_1 and F_2 in a way that yields linearizations achieving the maximum sequence alignment. Let n = max(n_1, n_2), and define b, d similarly. Our results are as follows:

A simple algorithm running in time 2^{O(bd)} n^2, establishing that the problem is fixed-parameter tractable (FPT) with respect to all four parameters b_1, d_1, b_2, d_2.

An algorithm running in time 2^{O(bd_2)} n^7, showing that even when one of the functions has an unbounded nesting depth, the problem remains in FPT.

A hardness result showing that the problem is NP-hard even when constrained to constant d_1, b_2, d_2.

To the best of our knowledge, this is the first systematic study of function merging with branch reordering from an algorithmic or complexity-theoretic perspective.

DOI

Amir K. GoharshadyUniversity of OxfordUnited Kingdom

## Persistent Iterators with Value Semantics

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/81/Persistent-Iterators-with-Value-Semantics)
DOI: [10.1145/3808324](https://doi.org/10.1145/3808324)

Iterators are a fundamental programming abstraction for traversing and modifying elements in containers in mainstream imperative languages such as C++. Iterators provide a uniform access mechanism that hides low-level implementation details of the underlying data structure. However, iterators over mutable containers suffer from well-known hazards including invalidation, aliasing, data races, and subtle side effects. Immutable data structures, as used in functional programming languages, avoid the pitfalls of mutation but rely on a very different programming model based on recursion and higher-order combinators (map, foldl, traverse, etc.) rather than iteration. However, these combinators are not always well-suited to expressing certain algorithms, and recursion can expose implementation details of the underlying data structure.

In this paper, we propose persistent iterators—a new abstraction that reconciles the familiar iterator-based programming style of imperative languages with the semantics of persistent data structures. A persistent iterator snapshots the version of its underlying container at creation, ensuring safety against invalidation and aliasing. Iterator operations (++, erase, etc.) operate on the iterator-local copy of the container, giving true value semantics: variables can be rebound to new persistent values while previous versions remain accessible. We implement our approach in the form of LibFpp—a C++ container library providing persistent vectors, maps, sets, strings, and other abstractions as persistent counterparts to the Standard Template Library (STL). Our evaluation shows that LibFpp retains the expressiveness of iterator-based programming, eliminates iterator-invalidation, and achieves asymptotic complexities comparable to STL implementations—albeit with the higher constant-factor overheads of persistence. Our design targets use cases where persistence and safety are desired, while allowing developers to retain familiar iterator-based programming patterns.

DOI

Yihe LiNational University of SingaporeSingapore

## Presynthesis: Towards Scaling Up Program Synthesis with Finer-Grained Abstract Semantics

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/45/Presynthesis-Towards-Scaling-Up-Program-Synthesis-with-Finer-Grained-Abstract-Semant)
DOI: [10.1145/3808288](https://doi.org/10.1145/3808288)

Abstract semantics has proven to be instrumental for accelerating search-based program synthesis, by enabling the sound pruning of a set of incorrect programs (without enumerating them). One may expect faster synthesis with increasingly finer-grained abstract semantics. Unfortunately, to the best of our knowledge, this is not the case, yet. The reason is because, as abstraction granularity increases—while fewer programs are enumerated—pruning becomes more costly. This imposes a fundamental limit on the overall synthesis performance, which we aim to address in this work.

Our key idea is to introduce an offline presynthesis phase, which consists of two steps. Given a DSL with abstract semantics, the first semantics modeling step constructs a tree automaton A for a space of inputs—such that, for any program P and for any considered input I, A has a run that corresponds to P's execution on I under abstract semantics. Then, the second step builds an oracle O for A. This O enables fast pruning during synthesis, by allowing us to efficiently find exactly those DSL programs that satisfy a given input-output example under abstract semantics.

We have implemented this presynthesis-based synthesis paradigm in a framework, Foresighter. On top of it, we have developed three instantiations for SQL, string transformation, and matrix manipulation. All of them significantly outperform prior work in the respective domains.

DOI

Rui DongUniversity of MichiganUnited States

## Pure Borrow: Linear Haskell Meets Rust-Style Borrowing

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/16/Pure-Borrow-Linear-Haskell-Meets-Rust-Style-Borrowing)
DOI: [10.1145/3808259](https://doi.org/10.1145/3808259)

A promising approach to unifying functional and imperative programming paradigms is to localize mutation using linear or affine types. Haskell, a purely functional language, was recently extended with linear types by Bernardy et al., in the name of Linear Haskell. However, it remained unknown whether such a pure language could safely support non-local borrowing in the style of Rust, where each borrower can be freely split and dropped without direct communication of ownership back to the lender.

We answer this question affirmatively with Pure Borrow, a novel framework that realizes Rust-style borrowing in Linear Haskell with purity. Notably, it features parallel state mutation with affine mutable references inside pure computation, unlike the IO and ST monads and existing Linear Haskell APIs. It also enjoys purity, lazy evaluation, first-class polymorphism and leak freedom, unlike Rust. We implement Pure Borrow simply as a library in Linear Haskell and demonstrate its power with a case study in parallel computing. We formalize the core of Pure Borrow and build a metatheory that works toward establishing safety, leak freedom and confluence, with a new, history-based model of borrowing.

DOI Pre-print

Yusuke MatsushitaKyoto UniversityJapan

## Responsive Parallelism with Dynamic and First-Class Priorities

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/91/Responsive-Parallelism-with-Dynamic-and-First-Class-Priorities)
DOI: [10.1145/3808334](https://doi.org/10.1145/3808334)

PriML, a language developed in recent work on {\em responsive parallelism}, extends traditional fine-grained parallel languages such as Cilk by allowing programmers to annotate threads with {\em priorities}. Programmers thus get the substantial throughput benefits of lightweight threads scheduled by a user-level runtime, while retaining the ability to use threads for responsive applications typically programmed with lower-level threading systems. PriML's type system guarantees the absence of {\em priority inversions}, costly performance errors in which high-priority threads are delayed by low-priority threads, enabling formal bounds on throughput and responsiveness, but at the cost of expressiveness: threads may not change priority once spawned and the priority of a thread is specified as a priority literal in the code (i.e., priorities are not {\em first-class}). This work relaxes the two assumptions above by tracking {\em sets of priorities} using techniques drawn from the literature on refinement types. We extend the graph-based cost models of responsive parallelism to incorporate first-class and changing priorities, and prove bounds on the throughput and responsiveness of well-typed programs in our extended language. We implement our type system extensions in the PriML compiler, and demonstrate the benefits of the extension using a concurrent web server as a case study.

DOI

Marelle LeónIllinois Institute of TechnologyUnited States

## Revisiting Partial Tracing for Safe, Efficient, and Concurrent Garbage Collection in Unmanaged Languages

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/67/Revisiting-Partial-Tracing-for-Safe-Efficient-and-Concurrent-Garbage-Collection-in-)
DOI: [10.1145/3808310](https://doi.org/10.1145/3808310)

Garbage collection (GC) remains a desirable yet elusive goal in unmanaged languages like C/C++ and Rust, where concurrent memory reclamation must be achieved without compiler or runtime support. Existing techniques face fundamental trade-offs among efficiency, safety, and ease of integration: tracing collectors like BDWGC incur costly stop-the-world pauses and unsafe conservative scanning, while reference counting schemes like CIRC are safe but introduce high overhead and require manual handling of cyclic data.

We present a safe, efficient, and easy-to-integrate concurrent GC library, revisiting partial tracing (PT), a concept initially conceived by Bacon et al. 22 years ago. PT is a hybrid approach that maintains reference counts for roots, ensuring safety through precise root identification, and traces from objects with non-zero counts, offering ease of integration by handling cyclic garbage. Although PT has historically been considered inefficient due to the high cost of root mutation, we overcome this limitation in two design steps. First, Concurrent Partial Tracing (CPT) introduces phase consensus, enabling concurrent phase coordination without mutator suspension and eliminating most reference-count updates during traversal. Second, Concurrent Deferred Partial Tracing (CDPT) further reduces overhead by replacing atomic root updates with a lightweight, hazard pointer (HP)-based mechanism safeguarded by a phase barrier. We show that CDPT outperforms automatic collectors like BDWGC and CIRC while being comparable to manual schemes like RCU, through both micro-benchmarks on concurrent data structures and a macro-benchmark on Moka, a production cache library.

DOI Pre-print

Jeonghyeon KimKAISTRepublic of Korea

## SAIL: Sound Abstract Interpreters with LLMs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/65/SAIL-Sound-Abstract-Interpreters-with-LLMs)
DOI: [10.1145/3808308](https://doi.org/10.1145/3808308)

How to construct globally sound abstract interpreters to safely approximate program behaviors remains a bottleneck in abstract interpretation. In this paper, we show the potential of using state-of-the-art LLMs to automate this tedious process. Focusing on the neural network verification area, we synthesize non-trivial sound abstract transformers across diverse abstract domains using LLMs to search within infinite space from scratch. We formalize the synthesis task as a constrained optimization problem, for which we design a novel mathematically grounded cost function that measures the degree of unsoundness of each generated candidate transformer, while enforcing hard syntactic and semantic validity constraints. Building on this formulation, we introduce SAIL, a novel unified framework that combines model generation, syntactic and semantic validation, and cost-function-based refinement to synthesize globally sound abstract transformers. Evaluation results show that SAIL not only matches the performance of manually designed transformers, but also is able to synthesize sound and high-precision transformers that do not exist in the literature for complex non-linear operators.

DOI

Qiuhan GuUniversity of Illinois Urbana-ChampaignUnited States

## SAQR-QC: A Logic for Scalable but Approximate Quantitative Reasoning about Quantum Circuits

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/41/SAQR-QC-A-Logic-for-Scalable-but-Approximate-Quantitative-Reasoning-about-Quantum-Ci)
DOI: [10.1145/3808284](https://doi.org/10.1145/3808284)

Reasoning about quantum programs remains a fundamental challenge, regardless of the programming model or computational paradigm. Existing verification techniques are insufficient – even for quantum circuits, a deliberately restricted model that lacks classical control, but still underpins many current quantum algorithms. Many existing formal methods require exponential time and space to represent and manipulate (representations of) assertions and judgments, making them impractical for quantum circuits with many qubits. This paper presents SAQR-QC, a logic for Scalable but Approximate Quantitative Reasoning about Quantum Circuits. SAQR-QC has three characteristics: (i) some deliberate loss of precision is built into it; (ii) it has a mechanism to help the accumulated loss of precision during a sequence of reasoning steps remain small; and (iii) every reasoning step is local – involving just a small number of qubits – making reasoning scalable. We demonstrate the effectiveness of SAQR-QC via two case studies: the verification of GHZ circuits involving non-Clifford gates, and the analysis of quantum phase estimation – a core subroutine in Shor's factoring algorithm.

DOI

Nengkun YuStony Brook UniversityUnited States

## Scalable Floating-Point Satisfiability via Staged Optimization

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/99/Scalable-Floating-Point-Satisfiability-via-Staged-Optimization)
DOI: [10.1145/3808342](https://doi.org/10.1145/3808342)

This work introduces StageSAT, a new approach to solving floating-point satisfiability that bridges SMT solving with numerical optimization. StageSAT reframes a floating-point formula as a series of optimization problems in three stages, each with increasing precision. It begins with a fast, projection-aided descent objective to efficiently guide the search toward a feasible region, then proceeds to bit-level accuracy with units-in-the-last-place (ULP)2 optimization and a final n-ULP lattice refinement to ensure correctness.

By construction, the final two stages use a representing function that evaluates to zero if and only if a candidate satisfies all constraints. Thus, whenever optimization drives the bit-precise objective to zero, the resulting assignment is a valid solution, providing a built-in guarantee of soundness: no spurious SAT results.

To further improve the search, StageSAT introduces a partial monotone descent property on linear constraints via an orthogonal projection technique, which prevents the optimizer from stalling on flat or misleading objective landscapes. Critically, this solver requires no heavy bit-level reasoning or specialized abstractions of floating-point arithmetic; it treats complex arithmetic as a black box, using runtime evaluations to navigate the input space.

We implement StageSAT and evaluate it on extensive benchmarks, including the SMT-COMP’25 floating-point suites and difficult cases from prior work. In our experiments, StageSAT proved both more scalable and more accurate than state-of-the-art optimization-based alternatives. It solved strictly more formulas than any competing solver under the same time budget. In fact, StageSAT found most of the satisfiable instances in our benchmarks and never produced a spurious model for an unsatisfiable formula.

This amounts to 99.4% recall on satisfiable cases with 0% false SAT in our benchmarks, exceeding the reliability of prior optimization-based solvers we tested. StageSAT also delivered significant speedups, often 5–10× faster, over traditional bit-precise SMT solvers and earlier numeric solvers. These results demonstrate that our staged optimization strategy can significantly improve both the performance and correctness of floating-point satisfiability solving.

DOI

Yuanzhuo ZhangVirginia TechUnited States

## Semantic Reification: A New Paradigm for Random Program Generation

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/25/Semantic-Reification-A-New-Paradigm-for-Random-Program-Generation)
DOI: [10.1145/3808268](https://doi.org/10.1145/3808268)

We introduce semantic reification, a novel paradigm for random program generation that centers on program semantics rather than syntax. Our key insight is to reformulate random program generation to capture two types of program semantics: (1) compile-time semantics (what a program can do), represented by the control flow graph (CFG), and (2) runtime semantics (what a program actually does), represented by execution paths within the CFG. For any CFG and any execution path on it, semantic reification constructs a program guaranteed to be well-behaved with respect to a specific input and output. This means that when executed with this input, the program deterministically follows the designated execution path to produce the expected output. This paradigm differs from existing work by supporting arbitrary control flow such as unbounded loops and irreducible regions, while still ensuring that the generated programs are semantically correct and terminating. We develop a practical realization of this paradigm. First, we introduce symbolic function reification that integrates a lightweight form of symbolic execution into the generation process to generate an individual, leaf function (i.e., a function that is free of function calls). Each leaf function satisfies the constraints of a given CFG and a selected execution path. Second, we compose multiple leaf functions into a larger, more complex program via semantics-preserving peephole rewriting, guided by an arbitrary call graph. Over five months, our implementation for C compilers, Reify, has uncovered 59 bugs in GCC and LLVM (57 confirmed, 27 fixed), 24 of which are long-latent. Among them, 36 are wrong-code bugs, many are high-priority issues, and most of them involve semantic characteristics overlooked by existing tools. We believe semantic reification opens new directions for research beyond compilers, such as validating debuggers, analyzers, and verifiers.

DOI Pre-print

Kavya ChopraETH ZurichSwitzerland

## Simplifying Safety Proofs with Forward-Backward Reasoning and Prophecy

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/98/Simplifying-Safety-Proofs-with-Forward-Backward-Reasoning-and-Prophecy)
DOI: [10.1145/3808341](https://doi.org/10.1145/3808341)

We propose an incremental approach for safety proofs that decomposes a proof with a complex inductive invariant into a sequence of simpler proof steps. Our proof system combines rules for (i) forward reasoning using inductive invariants, (ii) backward reasoning using inductive invariants of a time-reversed system, and (iii) prophecy steps that add witnesses for existentially quantified properties. We prove each rule sound and give a construction that recovers a single safe inductive invariant from an incremental proof. The construction of the invariant demonstrates the increased complexity of a single inductive invariant compared to the invariant formulas used in an incremental proof, which may have simpler Boolean structures and fewer quantifiers and quantifier alternations. Under natural restrictions on the available invariant formulas, each proof rule strictly increases proof power. That is, each rule allows to prove more safety problems with the same set of formulas. Thus, the incremental approach is able to reduce the search space of invariant formulas needed to prove safety of a given system. A case study on Paxos, several of its variants, and Raft demonstrates that forward-backward steps can remove complex Boolean structure while prophecy eliminates quantifiers and quantifier alternations.

DOI

Eden FrenkelTel Aviv UniversityIsrael

## SIMT-Step Execution: A Flexible Operational Semantics For GPU Subgroup Behavior

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/54/SIMT-Step-Execution-A-Flexible-Operational-Semantics-For-GPU-Subgroup-Behavior)
DOI: [10.1145/3808297](https://doi.org/10.1145/3808297)

GPU hardware implements a SIMT execution model, where small groups of threads, called subgroups (or warps in CUDA), execute synchronously. Languages expose this through high-performance subgroup-level APIs. However, providing precise subgroup semantics in languages is challenging, as compilers may transform the program, potentially disrupting source-level synchronous behavior even if the hardware is synchronous. As a result, no GPU programming language provides rigorous semantics for subgroup execution.

In this work, we present SIMT-Step, a formal and flexible operational semantics for subgroup execution. At its core is a new semantic object, dynamic basic blocks, which enables precise specification of converged subgroup execution. SIMT-Step then provides flexibility for the execution of instructions, which can be collective, synchronous, or independent. We propose several candidate instantiations of SIMT-Step and design a suite of idiomatic tests to distinguish them, highlighting counter-intuitive behavior that arises under relaxed variants. We implement SIMT-Step in TLA+ and validate the behavior of the idiomatic tests, all of which can be verified in under one second. Finally, to investigate how closely SIMT-Step models real-world GPU behavior, we conduct a large fuzzing campaign, spanning nine GPUs and seven vendors. Our results show that, despite hesitancy to provide guarantees in official specifications, most GPUs exhibit strongly synchronous behavior. Combined, these contributions provide both a theoretical foundation and practical tools for reasoning about subgroup semantics in GPU programming languages.

DOI Pre-print

Zheyuan ChenUniversity of California at Santa CruzUnited States

## Solvable Tuple Patterns and Their Applications to Program Verification

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/15/Solvable-Tuple-Patterns-and-Their-Applications-to-Program-Verification)
DOI: [10.1145/3808258](https://doi.org/10.1145/3808258)

Despite the recent progress of automated program verification techniques, fully automated verification of programs manipulating recursive data structures remains a challenge. We introduce solvable tuple patterns (STPs) and conjunctive STPs (CSTPs), novel formalisms for expressing and inferring invariants between list-like recursive data structures. A distinguishing feature of STPs is that they can be efficiently inferred from only a small number of positive samples; no negative samples are required. After presenting properties and inference algorithms of STPs and CSTPs, we show how to incorporate the CSTP inference into a CHC (Constrained Horn Clauses) solver supporting list-like data structures, which serves as a uniform backend for automated program verification tools. A CHC solver incorporating the (C)STP inference has won the ADT-LIN category of CHC-COMP 2025 by a significant margin.

DOI

Naoki KobayashiUniversity of TokyoJapan

## SparseZETA: Intelligent Auto-tuner for Designing High-Performance SpMV Programs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/70/SparseZETA-Intelligent-Auto-tuner-for-Designing-High-Performance-SpMV-Programs)
DOI: [10.1145/3808313](https://doi.org/10.1145/3808313)

Sparse matrix-vector multiplication (SpMV) is a crucial operation in scientific computing, graph analytics, and machine/deep learning. Its performance is highly sensitive to matrix sparsity patterns, necessitating tailored program designs. This paper introduces \textsc{SparseZETA}, an intelligent auto-tuner that generates high-performance, machine-designed SpMV programs by directly mimicking and composing human-expert actions. To efficiently navigate the vast design space, \textsc{SparseZETA} reformulates auto-tuning as a behavior-cloning problem: rather than costly exploration, it directly synthesizes programs by sequentially predicting actions in a one-pass decision-making process, guided by the real-time state of the evolving, partially constructed program designs.

A novel self-training mechanism further accelerates the collection of training data for the prediction models.

On NVIDIA A100 (and RTX 2080 Ti) GPUs, \textsc{SparseZETA} achieves average speedups of $1.27\times$–$15.66\times$ ($1.44\times$–$19.07\times$) over existing auto-tuners, human-designed programs, and a sparse compiler.

\textsc{SparseZETA} substantially reduces the human effort required to design SpMV programs, including sparse format creation and kernel implementation, cutting the design time from days or even months to an average of \SI{82.52}{ms} per matrix via lightweight inference on only one CPU.

DOI

Zhen DuInstitute of Computing Technology at Chinese Academy of SciencesChina

## SSA without Dominance for Higher-Order Programs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/43/SSA-without-Dominance-for-Higher-Order-Programs)
DOI: [10.1145/3808286](https://doi.org/10.1145/3808286)

Dominance is a fundamental concept in compilers based on static single assignment (SSA) form. It underpins a wide range of analyses and transformations and defines a core property of SSA: every use must be dominated by its definition. We argue that this reliance on dominance has become increasingly problematic—both in terms of precision and applicability to modern higher-order languages. First, control flow overapproximates data flow, which makes dominance-based analyses inherently imprecise. Second, dominance is well-defined only for first-order control-flow graphs (CFGs). More critically, higher-order programs violate the assumptions underlying SSA and classic CFGs: without an explicit CFG, the very notion that all uses of a variable must be dominated by its definition loses meaning.

We propose an alternative foundation based on free variables. In this view, 𝜙-functions and function parameters directly express data dependencies, enabling analyses traditionally built on dominance while improving precision and naturally extending to higher-order programs. We further present an efficient technique for maintaining free-variable sets in a mutable intermediate representation (IR). For analyses requiring additional structure, we introduce the nesting tree—a relaxed analogue of the dominator tree constructed from variable dependencies rather than control flow.

Our benchmarks demonstrate that the algorithms and data structures presented in this paper scale log-linearly with program size in practice.

DOI Pre-print

Roland LeißaUniversity of GöttingenGermany

## State Space Estimation for DPOR-Based Model Checkers

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/48/State-Space-Estimation-for-DPOR-Based-Model-Checkers)
DOI: [10.1145/3808291](https://doi.org/10.1145/3808291)

We study the estimation problem for concurrent programs: given a bounded program $P$, estimate the number of maximal Mazurkiewicz trace–equivalence classes induced by its interleavings. This quantity informs two practical questions for enumeration-based model checking: how long a model checking run is likely to take, and what fraction of the search space has been covered so far. We first show the counting problem is #P-hard even for restricted programs and, unless P = NP, inapproximable within any subexponential factor in polynomial time. Thus, we cannot expect efficient exact or randomized approximation algorithms. We give a Monte Carlo approach to find a polynomial-time unbiased estimator: we convert a stateless optimal DPOR algorithm into an unbiased estimator by viewing its exploration as a bounded-depth, bounded-width, tree whose leaves are the maximal Mazurkiewicz traces. A classical estimator by Knuth, when run on this tree, gives an unbiased estimation. In order to control the variance of the estimation, we apply stochastic enumeration by maintaining a small population of partial paths per depth whose evolution is coupled. We have implemented our estimator in the JMC model checker and evaluated it on shared-memory benchmarks. We find that with modest budgets, our estimator yields stable estimates—typically within a 20$%$ band—within a few hundred trials, even when the state space has $10^5–10^6$ classes. We also show how the same machinery estimates model-checking cost by weighting all explored traces, not only the maximal ones. Our algorithms provide the first provable poly-time unbiased estimators for counting Mazurkiewicz traces.

DOI Pre-print

A. R. BalasubramanianMPI-SWSGermany

## SuperCollider: Scalable and Effective Data Race Detection for CUDA

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/96/SuperCollider-Scalable-and-Effective-Data-Race-Detection-for-CUDA)
DOI: [10.1145/3808339](https://doi.org/10.1145/3808339)

Data races, which occur when two or more threads incorrectly access the same memory location without appropriate synchronization, cause CUDA programmers considerable pain. Even experts struggle to reason about extreme parallelism, multiple memory spaces and scopes, and diverse synchronization mechanisms. Races can manifest as subtle data corruption, deadlock, or livelock, which are difficult to reproduce in a debugging environment. To date, there is no generally reliable tool for identifying races in GPU programs at scale. State-of-the-art dynamic GPU race detectors attempt to detect data races by faithfully tracking the memory operations, barriers, and memory fences executed by tens of thousands of threads. While this complexity enables the detection of subtle races, it comes with a cost: existing tools incur substantial memory-footprint overheads (e.g., greater than 9x) and/or runtime overheads (e.g., 1000x), and tend to report false positives. This paper introduces SuperCollider, a simple race detector for CUDA that tracks only thread-level state, is agnostic to synchronization protocols, introduces no memory-footprint overhead, seamlessly handles shared, global, and tensor memory spaces, does not produce false positives, and is relatively fast. Although SuperCollider cannot detect all races, we demonstrate that it effectively catches many data races in professionally authored CUDA programs, including races that prior art cannot. Our approach exposed over 90 data races across libraries and CUDA benchmarks, and even found a race in the CUDA Programming Guide. Unlike prior art, SuperCollider can operate at the extreme scales required by modern GPU workloads.

DOI

Mark StephensonNVIDIAUnited States

## SuperDP: Differential Privacy Refutation via Supermartingales

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/53/SuperDP-Differential-Privacy-Refutation-via-Supermartingales)
DOI: [10.1145/3808296](https://doi.org/10.1145/3808296)

Differential privacy (DP) has established itself as one of the standards for ensuring privacy of individual data. However, reasoning about DP is a challenging and error-prone task, hence methods for formal verification and refutation of DP properties have received significant interest in recent years. In this work, we present a novel method for automated formal refutation of $\epsilon$-DP. Our method refutes $\epsilon$-DP by searching for a pair of inputs together with a non-negative function over outputs whose expected value on these two inputs differs by a significant amount. The two inputs and the non-negative function over outputs are computed simultaneously, by utilizing upper expectation supermartingales and lower expectation submartingales from probabilistic program analysis, which we leverage to introduce a sound and complete proof rule for $\epsilon$-DP refutation. To the best of our knowledge, our method is the first method for $\epsilon$-DP refutation to offer the following four desirable features: (1)~it is fully automated, (2)~it is applicable to stochastic mechanisms with sampling instructions from both discrete and continuous distributions, (3)~it provides soundness guarantees, and (4)~it provides semi-completeness guarantees. Our experiments show that our prototype tool SuperDP achieves superior performance compared to the state of the art and manages to refute $\epsilon$-DP for a number of challenging examples collected from the literature, including ones that were out of the reach of prior methods.

DOI

Krishnendu ChatterjeeIST AustriaAustria

## Supermartingales for Unique Fixed Points: A Unified Approach to Lower Bound Verification

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/105/Supermartingales-for-Unique-Fixed-Points-A-Unified-Approach-to-Lower-Bound-Verificat)
DOI: [10.1145/3808348](https://doi.org/10.1145/3808348)

Many quantitative properties of probabilistic programs can be characterized as least fixed points, but verifying their lower bounds remains a challenging problem.

We present a new approach to lower-bound verification that exploits and extends the connection between the uniqueness of fixed points and program termination.

The core technical tool is a generalization of ranking supermartingales, which serves as witnesses of the uniqueness of fixed points.

Our method provides a simple and unified reasoning principle applicable to a wide range of quantitative properties, including termination probability, the weakest preexpectation, expected runtime, higher moments of runtime, and conditional weakest preexpectation.

We provide a template-based algorithm for automated verification of lower bounds and demonstrate the effectiveness of the proposed method via experiments.

DOI

Satoshi KuraWaseda UniversityJapan

## SureDistrib: Verifying Almost-Sure Termination of Composite Asynchronous Byzantine Protocols

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/50/SureDistrib-Verifying-Almost-Sure-Termination-of-Composite-Asynchronous-Byzantine-Pr)
DOI: [10.1145/3808293](https://doi.org/10.1145/3808293)

Consensus algorithms play a central role in many distributed systems, including blockchains.

The most practical consensus algorithms are based on the partial synchrony model.

While partially synchronous protocols are relatively simple,

they cannot maintain liveness when the message delivery latency is uncertain.

Asynchronous protocols do not rely on bounded latency to maintain liveness,

but they are much more difficult to understand and implement, being usually described as a composition of several layers of algorithms.

Moreover, due to the FLP impossibility theorem, they only provide probabilistic liveness guarantees.

These factors make the correctness of asynchronous protocols challenging to verify, and there have been liveness bugs in these protocols that remain unnoticed for years.

We introduce SureDistrib, a formal framework for specifying and verifying probabilistic safety and liveness properties of asynchronous distributed protocols.

Our framework supports specifying probabilistic algorithms that depend on other probabilistic functionalities, such as binary agreement algorithms depending on common coins.

We define refinement relations for such systems, and prove composition lemmas that replace the underlay functionality with an implementation, so that the composed system refines the original system with an abstract underlay.

Based on our framework, we give the first mechanized proof that an asynchronous byzantine fault-tolerant binary agreement algorithm terminates with probability 1 (``almost-sure termination'').

DOI

Longfei QiuYale UniversityUnited States

## Syntactic Implicit Parameters with Static Overloading

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/93/Syntactic-Implicit-Parameters-with-Static-Overloading)
DOI: [10.1145/3808336](https://doi.org/10.1145/3808336)

Implicits provide a powerful mechanism for term-based inference, where “obvious” arguments can be omitted and inferred by the type checker. This can greatly reduce the programmer’s burden and improve the clarity of expression. As such, many languages support a form of implicits in practice, such as type classes in Haskell or Lean, or implicits in Scala. Unfortunately, many of these systems have become increasingly complex and often require significant implementation effort.

In this paper we take a fresh look at the design space with an arguably simpler approach based on two orthogonal features: syntactic implicit parameters and static overloading. Each of these features is limited in scope and has a straightforward implementation. Taken together though, they are surprisingly expressive and we believe they can cover many of the common usage scenarios of implicits in practice.

We formalize our system and provide various examples, and prove our elaboration is coherent. We also give an inference algorithm and show it is sound and complete. Our system is fully implemented in the Koka language, and we describe our experience with these features at scale, and discuss further extensions.

DOI Pre-print

Daan LeijenMicrosoft ResearchUnited States

## Synthesizing Backward Error Bounds, Backward

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/90/Synthesizing-Backward-Error-Bounds-Backward)
DOI: [10.1145/3808333](https://doi.org/10.1145/3808333)

Distinguished Paper

Backward stability is a desirable property for a well-designed numerical algorithm: given an input, a backward stable floating-point program produces the exact output for a nearby input. While automated tools for bounding the forward error of a numerical program are well-established, few existing tools target backward error analysis. We present a formal framework that enables sound, automated backward error analysis for a broad class of numerical programs. First, we propose a novel generalization of the definition of backward stability that is both compositional and flexible, satisfied by a wide range of floating-point operations. Second, based on this generalization, we develop the category Shel where morphisms model stable numerical programs, and show that structures in Shel support a rich variety of backward error analyses. Third, we implement a tool, eggshel, that automatically searches within a syntactic subcategory of Shel to prove backward stability for a given program. Our algorithm handles many programs with variable reuse, a known challenge in backward error analysis. We prove soundness of our algorithm and use our tool to synthesize backward error bounds for a suite of programs that were previously beyond the reach of automated analysis.

DOI Pre-print

Laura ZielinskiCornell UniversityUnited States

## The Downgrading Semantics of Memory Safety

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/17/The-Downgrading-Semantics-of-Memory-Safety)
DOI: [10.1145/3808260](https://doi.org/10.1145/3808260)

Memory safety is traditionally characterized in terms of bad things that cannot happen. This approach is currently embraced in the literature on formal methods for memory safety. However, a general semantic principle for memory safety, that implies the negative items, remains elusive.

This paper focuses on the allocator-specific aspects of memory safety, such as null-pointer dereference, use after free, double free, and heap overflow. To that extent, we propose a notion of gradual allocator independence that accurately captures the allocator-dependent aspects of memory safety. Our approach is inspired by the previously suggested connection between memory safety and noninterference, but extends that connection in a fundamentally important direction towards downgrading.

We consider a low-level language with access to an allocator that provides malloc and free primitives in a flat memory model. Pointers are just integers, and as such it is trivial to write memory-unsafe programs. The basic intuition of gradual allocator independence is that of noninterference, namely that allocators must not influence program execution. This intuition is refined in two important ways that account for the allocators running out-of-memory and for programs to have pointer-to-integer casts. The key insight of the definition is to treat these extensions as forms of downgrading and give them satisfactory technical treatment using the state-of-the-art information flow machinery.

DOI

René Rydhof HansenAalborg UniversityDenmark

## The Search for Constrained Random Generators

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/86/The-Search-for-Constrained-Random-Generators)
DOI: [10.1145/3808329](https://doi.org/10.1145/3808329)

Among the biggest challenges in property-based testing (PBT) is the constrained random generation problem: given a predicate on program values, randomly sample from the set of all values, and only values, satisfying that predicate. Efficient solutions to this problem are critical, since the executable specifications used by PBT often have preconditions that input values must satisfy in order to be valid test cases, and satisfying values are often sparsely distributed.

We propose a novel approach to this problem using deductive program synthesis. We present a set of synthesis rules, based on a denotational semantics of generators, that give rise to an automatic procedure for synthesizing correct generators. Our system handles recursive predicates by rewriting them as catamorphisms and then matching with appropriate anamorphisms; this is theoretically simpler than other approaches to synthesis for recursive functions, yet still extremely expressive.

Our implementation, Palamedes, is an extensible library for the Lean theorem prover. The synthesis algorithm itself is built out of standard proof-search tactics, reducing implementation burden and allowing the algorithm to benefit from further advances in Lean proof automation.

DOI

Harrison GoldsteinSUNY BuffaloUnited States

## Towards Removing Undef Values from LLVM IR

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/7/Towards-Removing-Undef-Values-from-LLVM-IR)
DOI: [10.1145/3808250](https://doi.org/10.1145/3808250)

Distinguished Paper

LLVM’s intermediate representation (IR) has two deferred undefined behavior (UB) values: undef and poison. The existence of these two values has been a persistent source of bugs. Reasoning about the correctness of analyses and optimizations for the regular cases is already tricky; ensuring that these are sound for all UB cases is highly non-trivial. Undef values, in particular, are one of the most misunderstood concepts of LLVM IR. On paper, the definition is simple: they represent an arbitrary value of the underlying type, and can yield a different value each time they are observed. However, this property makes even simple algebraic rewrites, such as replacing 2 × y with y + y, unsound in LLVM. Because reasoning about undef is hard, and the benefits of having it are limited, we have set a roadmap to eliminate it altogether from LLVM IR. The last remaining use of undef is the value of uninitialized memory, which has implications on the lowering of bitfields, as well as raw data copies and comparisons. In this paper, we propose an extension to LLVM IR that includes a raw memory value type and a freezing load. We show that these two constructs are sufficient to replace the remaining uses of undef in LLVM. Our implementation shows that these changes have minimal impact on both run-time and compile-time performance. By removing the final hurdle to eliminating undef from LLVM IR, this work paves the way for a simpler semantic model and easier reasoning about the soundness of IR analyses and optimizations.

DOI Pre-print

Pedro LoboINESC-ID; Instituto Superior Técnico - University of LisbonPortugal

## Trace-Guided Synthesis of Effectful Test Generators

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/21/Trace-Guided-Synthesis-of-Effectful-Test-Generators)
DOI: [10.1145/3808264](https://doi.org/10.1145/3808264)

Several recently proposed program logics have incorporated notions of \emph{underapproximation} into their design, enabling them to reason about reachability rather than safety. In this paper, we explore how similar ideas can be integrated into an expressive type and effect system. We use the resulting underapproximate type specifications to guide the synthesis of test generators that probe the behavior of effectful black-box systems. A key novelty of our type language is its ability to capture underapproximate behaviors of \emph{effectful} operations using symbolic traces that expose latent data and control dependencies, constraints that must be preserved by the test sequences the generator outputs. We implement this approach in a tool called \name{}, and evaluate it on a diverse range of applications by integrating \name{}'s synthesized generators into property-based testing frameworks like QCheck and model-checking tools like P. In both settings, the generators synthesized by \name{} are significantly more effective than the default testing strategy, and are competitive with state-of-the-art, handwritten solutions.

DOI

Zhe ZhouPurdue UniversityUnited States

## Typestate via Revocable Capabilities

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/80/Typestate-via-Revocable-Capabilities)
DOI: [10.1145/3808323](https://doi.org/10.1145/3808323)

Managing stateful resources safely and expressively is a longstanding challenge

in programming languages, especially in the presence of

aliasing. For example, scope-based constructs like Java's \texttt{synchronized} blocks offer

ease of reasoning, but they restrict expressiveness and parallelism.

Conversely,

imperative, flow-sensitive approaches enable fine-grained control, but they require

sophisticated typestate analyses and often burden programmers with explicit

state tracking.

In this work, we present a novel approach that unifies

the ease of scoped reasoning with the expressiveness of imperative typestate management.

Our design extends traditional flow-insensitive capability mechanisms to a flow-sensitive setting.

In particular, we decouple capability

lifetimes from lexical scopes, allowing functions to receive, revoke, or return

capabilities in a flow-sensitive manner,

building on existing mechanisms for the safety and ergonomics of

scoped capability programming.

We implement our approach as an extension to the Scala 3 compiler,

leveraging path-dependent types and implicit resolution to enable concise,

statically safe, and expressive typestate programming.

Our prototype generically supports

a wide range of patterns, including file operations, advanced locking

protocols, DOM construction, and session types,

showing that

expressive and safe typestate management can be achieved with minimal extensions

to an existing language with capability support.

DOI

Songlin JiaPurdue UniversityUnited States

## Uniformity Analysis in the WebGPU Shading Language

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/88/Uniformity-Analysis-in-the-WebGPU-Shading-Language)
DOI: [10.1145/3808331](https://doi.org/10.1145/3808331)

The WebGPU programming model brings general-purpose GPU programming to the web, allowing untrusted JavaScript to issue parallel workloads to client GPUs.

To ensure reliability, WebGPU mandates \emph{uniformity analysis}—a static check that rejects programs that could cause \emph{barrier divergence}, a GPU control-flow error that can hang execution and require OS-level recovery.

While traditional GPU models treat barrier divergence as undefined behaviour, WebGPU's need for safety and reliability makes this unacceptable.

%

We present the first comprehensive formal and practical study of uniformity analysis in WebGPU, identifying four key issues and making corresponding contributions:

%

(1) \emph{Lack of definition:}

The analysis currently defines non-uniform programs only as those it rejects, without an independent notion of barrier divergence.

We provide an operational semantics for TinyWGSL, a core calculus of the WebGPU Shading Language (WGSL), developed in consultation with WGSL specification editors and implementers. This semantics rigorously defines barrier divergence in the context of WGSL for the first time.

%

(2) \emph{Complex specification:} The current description of uniformity analysis in WGSL is lengthy and imprecise.

We reformulate it via concise formal rules for TinyWGSL and argue their soundness with respect to our semantics.

%

(3) \emph{Lack of soundness and precision:} Using our semantics, we expose soundness and precision flaws in the analysis as presented in the WGSL specification.

In response, we have proposed four significant changes to the specification (all accepted).

%

(4) \emph{Testing difficulty:}

The complex, semi-formal definition of uniformity in the WGSL specification makes it hard to test implementations.

We mechanise uniformity analysis in Alloy and use Alloy's test generation to stress-test the Chromium implementation,

revealing specification–implementation discrepancies and a bug in the Chromium implementation.

%

Overall, our work resolves an important GPU programming problem (rigorously defining barrier divergence), brings an interesting new analysis to the attention of the PL community, and demonstrates the impact of applying formal PL techniques to an important industrial language specification.

DOI

James Lee-JonesImperial College LondonUnited Kingdom

## Verification Modulo Tested Library Contracts

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/62/Verification-Modulo-Tested-Library-Contracts)
DOI: [10.1145/3808305](https://doi.org/10.1145/3808305)

We consider the problem of verification modulo tested library

contracts as a step towards automating the verification of client

programs that use complex libraries.

We formulate this problem as the synthesis of modular contracts for the

library methods used by the client that are adequate to prove the client correct, and

that also pass the scrutiny of a testing engine that tests the library against these contracts.

We also consider a new form of method contracts called contextual contracts that arise in this setting

that hold in the context of the client program, and

can often be simpler and easier to infer than classical modular contracts.

We provide a counterexample-guided learning framework to solve this

problem, in which the synthesizer interacts with a constraint solver

as well as the testing engine in order to infer adequate modular/contextual

method contracts and inductive invariants for the client.

The main synthesis engines we use are generalizing CHC solvers that are realized using ICE learning algorithms.

We realize this framework in a tool called Dualis

and show its efficacy on benchmarks where clients

call large libraries.

DOI

Abhishek UpparIISc BangaloreIndia

## Verification of Recursively Defined Quantum Circuits

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/30/Verification-of-Recursively-Defined-Quantum-Circuits)
DOI: [10.1145/3808273](https://doi.org/10.1145/3808273)

Distinguished Paper

Recursive techniques have recently been introduced into quantum programming so that a variety of large quantum circuits and algorithms can be elegantly and compactly programmed. In this paper, we present a proof system for formal verification of the correctness of recursively defined quantum circuits. The soundness and (relative) completeness of the proof system are established. To demonstrate its effectiveness, we present a series of application examples, including formal verification of multi-qubit controlled gates, a quantum circuit for generating multi-qubit GHZ (Greenberger-Horne-Zeilinger) states, and more sophisticated quantum algorithms with recursive structures such as the quantum Fourier transform, quantum state preparation, and quantum random access memories (QRAMs).

DOI

Mingsheng YingUniversity of Technology SydneyAustralia

## Verifying Array Properties in Pure Data-Parallel Programs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/61/Verifying-Array-Properties-in-Pure-Data-Parallel-Programs)
DOI: [10.1145/3808304](https://doi.org/10.1145/3808304)

In functional data-parallel programs, index array computations are separated into sequences of bulk-parallel operators—map, prefix sum, scatter—and used to gather or scatter data array elements, thus determining data array properties. This programming style is problematic for general-purpose verification frameworks (e.g., Dafny, F*, Liquid Haskell), which are flexible and powerful, but require verbose annotations and non-trivial user proofs, making them inaccessible to non-experts. We present a \emph{compiler approach} to verifying array properties with high automation, aimed at making verification of data-parallel programs more accessible to users without verification expertise. We support a small but powerful predefined set of properties—equivalence, range, injectivity, bijectivity, monotonicity, filtering, partitioning—that enable the compiler to (automatically) reason at a higher level of abstraction. We evaluate our approach on challenging applications with non-linear indexing, including graph algorithms, Cooley-Tukey FFT, filtering, multi-way partitioning, and flattened irregular nested parallel programs that are difficult to verify, such as batch operations on arrays of different sizes.

DOI

Nikolaj Hey HinnerskovUniversity of CopenhagenDenmark

## Versioned E-Graphs

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/6/Versioned-E-Graphs)
DOI: [10.1145/3808249](https://doi.org/10.1145/3808249)

Distinguished Artifact

E-Graphs are an efficient encoding for discovering and maintaining sets of equalities, commonly adopted in the context of formal proofs, program analysis, and optimization. In several scenarios, equalities may hold only conditionally, i.e., under certain assumptions. For example, in automated provers the proof is often split into multiple branches, such that each branch considers a different set of equalities. A limitation of traditional e-graphs is that they can only encode a single set of equalities at a time. Conditional equalities are then handled by maintaining multiple e-graphs, e.g., one for each branch in the proof, which is inefficient as equalities shared among branches are simply replicated many times.

In this paper, we introduce versioned e-graphs, which efficiently encode multiple equivalence sets at the same time, maximizing shared information among them. We formalize for versioned e-graphs and prove their correctness. We evaluate our solution against widely-adopted solutions which maintain multiple e-graphs and show that versioned e-graphs are up to 5-30% more memory efficient and up to 4x faster depending on the case study, especially when solution spaces are large both in explored program terms and number of branches.

DOI Pre-print

Jahrim Gabriele CesarioUniversity of St. GallenSwitzerland

## VerusBelt: A Semantic Foundation for Verus’s Proof-Oriented Extensions to the Rust Type System

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/82/VerusBelt-A-Semantic-Foundation-for-Verus-s-Proof-Oriented-Extensions-to-the-Rust-Ty)
DOI: [10.1145/3808325](https://doi.org/10.1145/3808325)

Distinguished ArtifactDistinguished Paper

Verus is a verification tool for the Rust programming language that has already been put to use in several significant systems verification efforts. Verus offers a distinctive approach among Rust verification systems in that, in addition to offering fast SMT-based automation, it supports verification of both safe and unsafe Rust code in a single, unified framework. It achieves this by providing users with a range of proof-oriented types—types introduced specifically by Verus to aid in verification—on top of which one can then build verified implementations of Rust APIs that would otherwise require the use of unsafe Rust features.

In this paper, we develop VerusBelt, the first semantic soundness proof for a significant subset of Verus. In addition to modeling the full range of Verus's core proof-oriented types—including cells, invariants, resource algebras, and storage protocols—VerusBelt accounts (for the first time) for full-fledged Rust lifetimes, concurrency and thread safety, and mutable borrows. A central challenge involves building a model of shared borrows that is generic enough to support storage protocols—we tackle this by marrying RustBelt's lifetime logic with the Leaf library for temporary resource sharing in Iris. All our proofs are mechanized in Iris/Rocq.

DOI

Travis HanceMPI-SWSGermany

## Virtualizing Continuations

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/46/Virtualizing-Continuations)
DOI: [10.1145/3808289](https://doi.org/10.1145/3808289)

Effect handlers and multishot continuations are powerful abstractions for managing control flow; together, they offer concise and modular ways to express and handle nondeterminism, randomness, and more. However, implementing multishot continuations in the presence of stack-allocated lexical resources—lexical effect handlers in particular—is challenging, since stack copying invalidates references to these resources.

We present a novel implementation strategy for lexical effect handlers that fully supports multishot continuations. The key idea is to virtualize the stack space used by continuations. Each stack-allocated handler instance is assigned a virtual address, and all effect invocations through these virtual addresses are mediated by an address translation mechanism. A software-based memory management unit in the runtime system performs these translations efficiently, exploiting the lexical scoping discipline of effect handlers.

We capture the essence of our approach via a new operational semantics for lexical effect handlers and prove it correct with respect to the standard semantics. We also implement it in a compiler and runtime system. Compared to prior languages with lexical effect handlers, our implementation increases expressivity by fully supporting multishot continuations—and, as a happy consequence, unlocks significant performance gains by enabling parallel execution of multishot continuations.

DOI

Cong MaUniversity of WaterlooCanada

## Weighted NetKAT: A Programming Language For Quantitative Network Verification

Source: [official event details](https://pldi26.sigplan.org/details/pldi-2026-papers/75/Weighted-NetKAT-A-Programming-Language-For-Quantitative-Network-Verification)
DOI: [10.1145/3808318](https://doi.org/10.1145/3808318)

We introduce weighted NetKAT, a domain-specific language for modeling and verifying quantitative network properties. The language is parametric on a semiring, enabling the treatment of a wide range of quantities in a uniform way. We provide a denotational semantics and an equivalent operational semantics, the latter based on a novel model of weighted NetKAT automata (WNKA) capturing the stateful behavior of our language. With WNKA, we obtain a class of generic decision procedures for reasoning about quantitative safety and reachability in a fully automatic way, even in the presence of possibly unbounded iteration. We demonstrate the applicability of our framework in a case study using Internet2's Abilene network as the underlying topology.

DOI

Emmanuel Suárez AcevedoCornell UniversityUnited States
