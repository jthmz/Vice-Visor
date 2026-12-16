import { DurableObject } from "cloudflare:workers";
import { DailyVisits, handle } from "./pulse.mjs";

// Only the edge handler sees HTTP requests. The singleton receives bounded
// values via RPC, never headers, URLs, raw tokens or Cloudflare metadata.
export class Pulse extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.visits = new DailyVisits(ctx.storage);
  }

  async receive(operation) { return this.visits.receive(operation); }
  async alarm() { return this.visits.expire(); }
}

export default { fetch: handle };
