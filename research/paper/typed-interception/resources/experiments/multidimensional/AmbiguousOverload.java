package aegis.experiment;

import aegis.experiment.Scheduling.*;

/** No intersection declaration: Java rejects the incomparable overloads. */
final class AmbiguousOverload {
    interface MissingMeet {
        Plan schedule(Job job, Target target);
        VectorPlan schedule(VectorJob job, Target target);
        AcceleratedPlan schedule(Job job, Accelerator target);
    }

    static Plan invalid(MissingMeet service, VectorJob job, Accelerator target) {
        return service.schedule(job, target);
    }
}
