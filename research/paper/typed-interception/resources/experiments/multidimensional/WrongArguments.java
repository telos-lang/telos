package aegis.experiment;

import aegis.experiment.Scheduling.*;

/** A statically known intersection arm requires both specialized arguments. */
final class WrongArguments {
    static void invalid(Service service) {
        Scheduling.replicate(Scheduling.INTERSECTION, service, service, new Job(), new Target());
    }
}
