import aegis.Domain.Artifact;
import aegis.Domain.Backend;
import aegis.Domain.BuildService;
import aegis.Domain.Job;

/**
 * Negative control: Java cannot choose a concrete build overload solely
 * because the runtime Job value belongs to one of its sealed subtypes.
 *
 * <p>Expected: no applicable overload. An explicit narrowing dispatcher
 * or typed operation object is needed.
 */
class BroadOverload {

    static Artifact invalid(BuildService service, Job job) {
        return service.build(job, Backend.LOCAL);
    }
}
