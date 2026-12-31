use crate::{
    client::{PreparedCommand, prepare_command},
    resp::{cmd, serialize_flag},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::HashMap;

/// A group of Redis commands related to [`Streams`](https://redis.io/docs/data-types/streams/)
/// # See Also
/// [Redis Generic Commands](https://redis.io/commands/?group=stream)
/// [Streams tutorial](https://redis.io/docs/data-types/streams-tutorial/)
pub trait StreamCommands<'a>: Sized {
    /// The XACK command removes one or multiple messages
    /// from the Pending Entries List (PEL) of a stream consumer group
    ///
    /// # Return
    /// The command returns the number of messages successfully acknowledged.
    /// Certain message IDs may no longer be part of the PEL (for example because they have already been acknowledged),
    /// and XACK will not count them as successfully acknowledged.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xack/>](https://redis.io/commands/xack/)
    fn xack(
        self,
        key: impl Serialize,
        group: impl Serialize,
        ids: impl Serialize,
    ) -> PreparedCommand<'a, Self, usize> {
        prepare_command(self, cmd("XACK").key(key).arg(group).arg(ids))
    }

    /// Release pending messages back to the group's PEL without acknowledging
    /// them, so another consumer can pick them up immediately.
    ///
    /// Unlike [`xack`](StreamCommands::xack), the entries stay in the PEL. They
    /// lose their owner and their idle time is reset to `0`, which puts them at
    /// the head of the PEL and makes them claimable right away — no waiting for
    /// the `min-idle-time` of [`xclaim`](StreamCommands::xclaim) or
    /// [`xautoclaim`](StreamCommands::xautoclaim). That is what makes it useful
    /// on a graceful shutdown, a consumer-side failure, or a poison message.
    ///
    /// # Return
    /// The number of messages released. Ids that were not pending in the group
    /// are ignored and not counted.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xnack/>](https://redis.io/commands/xnack/)
    fn xnack(
        self,
        key: impl Serialize,
        group: impl Serialize,
        mode: XNackMode,
        ids: impl Serialize,
        options: XNackOptions,
    ) -> PreparedCommand<'a, Self, usize> {
        prepare_command(
            self,
            cmd("XNACK")
                .key(key)
                .arg(group)
                .arg(mode)
                .arg("IDS")
                .arg_with_count(ids)
                .arg(options),
        )
    }

    /// Appends the specified stream entry to the stream at the specified key.
    ///
    /// # Return
    /// the ID of the added entry.
    ///
    /// The ID is the one auto-generated if * is passed as ID argument,
    /// otherwise the command just returns the same ID specified by the user during insertion.
    ///
    /// The command returns a Null reply when used with create_stream=false and the key doesn't exist.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xadd/>](https://redis.io/commands/xadd/)
    fn xadd<R: DeserializeOwned>(
        self,
        key: impl Serialize,
        stream_id: impl Serialize,
        items: impl Serialize,
        options: XAddOptions,
    ) -> PreparedCommand<'a, Self, R> {
        prepare_command(
            self,
            cmd("XADD").key(key).arg(options).arg(stream_id).arg(items),
        )
    }

    /// Sets the last delivered id of a stream, and optionally the two counters
    /// that go with it.
    ///
    /// The id can only move forward: an id lower than the stream's current top
    /// entry is refused, as is a stream that does not exist. Intended for
    /// tooling that rebuilds a stream's metadata — replication, migration,
    /// tests — not for regular production.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xsetid/>](https://redis.io/commands/xsetid/)
    fn xsetid(
        self,
        key: impl Serialize,
        last_id: impl Serialize,
        options: XSetIdOptions,
    ) -> PreparedCommand<'a, Self, ()> {
        prepare_command(self, cmd("XSETID").key(key).arg(last_id).arg(options))
    }

    /// Sets the idempotent message processing (IDMP) parameters of a stream.
    ///
    /// The stream must already exist, and at least one of the two parameters
    /// must be given. Changing either value clears the stream's IDMP map, so
    /// every idempotent id recorded so far is forgotten.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xcfgset/>](https://redis.io/commands/xcfgset/)
    fn xcfgset(
        self,
        key: impl Serialize,
        options: XCfgSetOptions,
    ) -> PreparedCommand<'a, Self, ()> {
        prepare_command(self, cmd("XCFGSET").key(key).arg(options))
    }

    /// This command transfers ownership of pending stream entries that match the specified criteria.
    ///
    /// # Return
    /// An instance of StreamAutoClaimResult
    ///
    /// # See Also
    /// [<https://redis.io/commands/xautoclaim/>](https://redis.io/commands/xautoclaim/)
    fn xautoclaim<R: DeserializeOwned>(
        self,
        key: impl Serialize,
        group: impl Serialize,
        consumer: impl Serialize,
        min_idle_time: u64,
        start: impl Serialize,
        options: XAutoClaimOptions,
    ) -> PreparedCommand<'a, Self, XAutoClaimResult<R>> {
        prepare_command(
            self,
            cmd("XAUTOCLAIM")
                .key(key)
                .arg(group)
                .arg(consumer)
                .arg(min_idle_time)
                .arg(start)
                .arg(options),
        )
    }

    /// In the context of a stream consumer group, this command changes the ownership of a pending message,
    /// so that the new owner is the consumer specified as the command argument.
    ///
    /// # Return
    /// The ID of the added entry.
    ///
    /// The ID is the one auto-generated if * is passed as ID argument,
    /// otherwise the command just returns the same ID specified by the user during insertion.
    ///
    /// The command returns a Null reply when used with create_stream=false and the key doesn't exist.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xclaim/>](https://redis.io/commands/xclaim/)
    fn xclaim<R: DeserializeOwned>(
        self,
        key: impl Serialize,
        group: impl Serialize,
        consumer: impl Serialize,
        min_idle_time: u64,
        ids: impl Serialize,
        options: XClaimOptions,
    ) -> PreparedCommand<'a, Self, R> {
        prepare_command(
            self,
            cmd("XCLAIM")
                .key(key)
                .arg(group)
                .arg(consumer)
                .arg(min_idle_time)
                .arg(ids)
                .arg(options),
        )
    }

    /// Removes the specified entries from a stream, and returns the number of entries deleted.
    ///
    /// # Return
    /// The number of entries actually deleted.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xdel/>](https://redis.io/commands/xdel/)
    fn xdel(self, key: impl Serialize, ids: impl Serialize) -> PreparedCommand<'a, Self, usize> {
        prepare_command(self, cmd("XDEL").key(key).arg(ids))
    }

    /// Removes the specified entries from a stream, controlling what happens to
    /// the consumer-group references of the removed entries (Redis 8.2).
    ///
    /// `policy` accepts a [`StreamEntryDeletionPolicy`] or `None`, in which case
    /// the server applies `KEEPREF`.
    ///
    /// # Return
    /// One status code per requested id, in request order:
    /// * `1` the entry was deleted
    /// * `-1` no such entry
    /// * `2` the entry was not deleted because the policy forbade it
    ///   (`ACKED` with the entry still pending in a consumer group)
    ///
    /// # See Also
    /// [<https://redis.io/commands/xdelex/>](https://redis.io/commands/xdelex/)
    fn xdelex(
        self,
        key: impl Serialize,
        policy: impl Into<Option<StreamEntryDeletionPolicy>>,
        ids: impl Serialize,
    ) -> PreparedCommand<'a, Self, Vec<i64>> {
        prepare_command(
            self,
            cmd("XDELEX")
                .key(key)
                .arg(policy.into())
                .arg("IDS")
                .arg_with_count(ids),
        )
    }

    /// Acknowledges and deletes one or multiple messages for a stream consumer
    /// group in a single round trip (Redis 8.2).
    ///
    /// `policy` accepts a [`StreamEntryDeletionPolicy`] or `None`, in which case
    /// the server applies `KEEPREF`.
    ///
    /// # Return
    /// One status code per requested id, in request order:
    /// * `1` the entry was acknowledged and deleted
    /// * `-1` no such entry
    /// * `2` the entry was acknowledged but not deleted because the policy
    ///   forbade it (`ACKED` with the entry still pending in another group)
    ///
    /// # See Also
    /// [<https://redis.io/commands/xackdel/>](https://redis.io/commands/xackdel/)
    fn xackdel(
        self,
        key: impl Serialize,
        group: impl Serialize,
        policy: impl Into<Option<StreamEntryDeletionPolicy>>,
        ids: impl Serialize,
    ) -> PreparedCommand<'a, Self, Vec<i64>> {
        prepare_command(
            self,
            cmd("XACKDEL")
                .key(key)
                .arg(group)
                .arg(policy.into())
                .arg("IDS")
                .arg_with_count(ids),
        )
    }

    /// This command creates a new consumer group uniquely identified by `groupname` for the stream stored at `key`.
    ///
    /// # Return
    /// * `true` success
    /// * `false`failure
    ///
    /// # See Also
    /// [<https://redis.io/commands/xgroup-create/>](https://redis.io/commands/xgroup-create/)
    fn xgroup_create(
        self,
        key: impl Serialize,
        groupname: impl Serialize,
        id: impl Serialize,
        options: XGroupCreateOptions,
    ) -> PreparedCommand<'a, Self, bool> {
        prepare_command(
            self,
            cmd("XGROUP")
                .arg("CREATE")
                .key(key)
                .arg(groupname)
                .arg(id)
                .arg(options),
        )
    }

    /// Create a consumer named `consumername` in the consumer group `groupname``
    /// of the stream that's stored at `key.
    ///
    /// # Return
    /// * `true` success
    /// * `false`failure
    ///
    /// # See Also
    /// [<https://redis.io/commands/xgroup-createconsumer/>](https://redis.io/commands/xgroup-createconsumer/)
    fn xgroup_createconsumer(
        self,
        key: impl Serialize,
        groupname: impl Serialize,
        consumername: impl Serialize,
    ) -> PreparedCommand<'a, Self, bool> {
        prepare_command(
            self,
            cmd("XGROUP")
                .arg("CREATECONSUMER")
                .key(key)
                .arg(groupname)
                .arg(consumername),
        )
    }

    /// The XGROUP DELCONSUMER command deletes a consumer from the consumer group.
    ///
    /// # Return
    /// The number of pending messages that the consumer had before it was deleted
    ///
    /// # See Also
    /// [<https://redis.io/commands/xgroup-delconsumer/>](https://redis.io/commands/xgroup-delconsumer/)
    fn xgroup_delconsumer(
        self,
        key: impl Serialize,
        groupname: impl Serialize,
        consumername: impl Serialize,
    ) -> PreparedCommand<'a, Self, usize> {
        prepare_command(
            self,
            cmd("XGROUP")
                .arg("DELCONSUMER")
                .key(key)
                .arg(groupname)
                .arg(consumername),
        )
    }

    /// The XGROUP DESTROY command completely destroys a consumer group.
    ///
    /// # Return
    /// * `true` success
    /// * `false`failure
    ///
    /// # See Also
    /// [<https://redis.io/commands/xgroup-destroy/>](https://redis.io/commands/xgroup-destroy/)
    fn xgroup_destroy(
        self,
        key: impl Serialize,
        groupname: impl Serialize,
    ) -> PreparedCommand<'a, Self, bool> {
        prepare_command(self, cmd("XGROUP").arg("DESTROY").key(key).arg(groupname))
    }

    /// The command returns a helpful text describing the different XGROUP subcommands.
    ///
    /// # Return
    /// An array of strings.
    ///
    /// # Example
    /// ```
    /// # use rustis::{
    /// #    client::Client,
    /// #    commands::StreamCommands,
    /// #    Result,
    /// # };
    /// #
    /// # #[tokio::main]
    /// # async fn main() -> Result<()> {
    /// #    let client = Client::connect("127.0.0.1:6379").await?;
    /// let result: Vec<String> = client.xgroup_help().await?;
    /// assert!(result.iter().any(|e| e == "HELP"));
    /// #   Ok(())
    /// # }
    /// ```
    ///
    /// # See Also
    /// [<https://redis.io/commands/xgroup-help/>](https://redis.io/commands/xgroup-help/)
    #[must_use]
    fn xgroup_help(self) -> PreparedCommand<'a, Self, Vec<String>>
    where
        Self: Sized,
    {
        prepare_command(self, cmd("XGROUP").arg("HELP"))
    }

    /// Set the last delivered ID for a consumer group.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xgroup-setid/>](https://redis.io/commands/xgroup-setid/)
    fn xgroup_setid(
        self,
        key: impl Serialize,
        groupname: impl Serialize,
        id: impl Serialize,
        entries_read: Option<usize>,
    ) -> PreparedCommand<'a, Self, ()> {
        prepare_command(
            self,
            cmd("XGROUP")
                .arg("SETID")
                .key(key)
                .arg(groupname)
                .arg(id)
                .arg(entries_read.map(|e| ("ENTRIESREAD", e))),
        )
    }

    /// This command returns the list of consumers that belong to the `groupname` consumer group of the stream stored at `key`.
    ///
    /// # Return
    /// A collection of XConsumerInfo.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xinfo-consumers/>](https://redis.io/commands/xinfo-consumers/)
    fn xinfo_consumers(
        self,
        key: impl Serialize,
        groupname: impl Serialize,
    ) -> PreparedCommand<'a, Self, Vec<XConsumerInfo>> {
        prepare_command(
            self,
            cmd("XINFO")
                .arg("CONSUMERS")
                .key(key)
                .arg(groupname)
                .readonly(),
        )
    }

    /// This command returns the list of consumers that belong
    /// to the `groupname` consumer group of the stream stored at `key`.
    ///
    /// # Return
    /// A collection of XGroupInfo.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xinfo-groups/>](https://redis.io/commands/xinfo-groups/)
    fn xinfo_groups(self, key: impl Serialize) -> PreparedCommand<'a, Self, Vec<XGroupInfo>> {
        prepare_command(self, cmd("XINFO").arg("GROUPS").key(key).readonly())
    }

    /// The command returns a helpful text describing the different XINFO subcommands.
    ///
    /// # Return
    /// An array of strings.
    ///
    /// # Example
    /// ```
    /// # use rustis::{
    /// #    client::Client,
    /// #    commands::StreamCommands,
    /// #    Result,
    /// # };
    /// #
    /// # #[tokio::main]
    /// # async fn main() -> Result<()> {
    /// #    let client = Client::connect("127.0.0.1:6379").await?;
    /// let result: Vec<String> = client.xinfo_help().await?;
    /// assert!(result.iter().any(|e| e == "HELP"));
    /// #   Ok(())
    /// # }
    /// ```
    ///
    /// # See Also
    /// [<https://redis.io/commands/xinfo-help/>](https://redis.io/commands/xinfo-help/)
    #[must_use]
    fn xinfo_help(self) -> PreparedCommand<'a, Self, Vec<String>>
    where
        Self: Sized,
    {
        prepare_command(self, cmd("XINFO").arg("HELP"))
    }

    /// This command returns information about the stream stored at `key`.
    ///
    /// # Return
    /// A collection of XGroupInfo.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xinfo-stream/>](https://redis.io/commands/xinfo-stream/)
    fn xinfo_stream(
        self,
        key: impl Serialize,
        options: XInfoStreamOptions,
    ) -> PreparedCommand<'a, Self, XStreamInfo> {
        prepare_command(
            self,
            cmd("XINFO").arg("STREAM").key(key).arg(options).readonly(),
        )
    }

    /// Returns the number of entries inside a stream.
    ///
    /// # Return
    /// The number of entries of the stream at `key`.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xrange/>](https://redis.io/commands/xrange/)
    fn xlen(self, key: impl Serialize) -> PreparedCommand<'a, Self, usize> {
        prepare_command(self, cmd("XLEN").key(key).readonly())
    }

    /// The XPENDING command is the interface to inspect the list of pending messages.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xpending/>](https://redis.io/commands/xpending/)
    fn xpending(
        self,
        key: impl Serialize,
        group: impl Serialize,
    ) -> PreparedCommand<'a, Self, XPendingResult> {
        prepare_command(self, cmd("XPENDING").key(key).arg(group).readonly())
    }

    /// The XPENDING command is the interface to inspect the list of pending messages.
    ///
    ///
    /// # Return
    /// A collection of (`XPendingMessageResult`)[XPendingMessageResult]
    ///
    /// # See Also
    /// [<https://redis.io/commands/xpending/>](https://redis.io/commands/xpending/)
    fn xpending_with_options<R: DeserializeOwned>(
        self,
        key: impl Serialize,
        group: impl Serialize,
        options: XPendingOptions,
    ) -> PreparedCommand<'a, Self, R> {
        prepare_command(
            self,
            cmd("XPENDING").key(key).arg(group).arg(options).readonly(),
        )
    }

    /// The command returns the stream entries matching a given range of IDs.
    ///
    /// # Return
    /// A collection of (`StreamEntry`)[StreamEntry]
    ///
    /// The command returns the entries with IDs matching the specified range.
    /// The returned entries are complete, that means that the ID and all the fields they are composed are returned.
    /// Moreover, the entries are returned with their fields and values in the exact same order as XADD added them.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xrange/>](https://redis.io/commands/xrange/)
    fn xrange<R: DeserializeOwned>(
        self,
        key: impl Serialize,
        start: impl Serialize,
        end: impl Serialize,
        count: Option<usize>,
    ) -> PreparedCommand<'a, Self, R> {
        prepare_command(
            self,
            cmd("XRANGE")
                .key(key)
                .arg(start)
                .arg(end)
                .arg(count.map(|c| ("COUNT", c)))
                .readonly(),
        )
    }

    /// Read data from one or multiple streams,
    /// only returning entries with an ID greater than the last received ID reported by the caller.
    ///
    /// # Return
    /// A collection of (`StreamEntry`)[StreamEntry]
    ///
    /// # See Also
    /// [<https://redis.io/commands/xread/>](https://redis.io/commands/xread/)
    fn xread<R: DeserializeOwned>(
        self,
        options: XReadOptions,
        keys: impl Serialize,
        ids: impl Serialize,
    ) -> PreparedCommand<'a, Self, R> {
        prepare_command(
            self,
            cmd("XREAD")
                .arg(options)
                .arg("STREAMS")
                .keys(keys)
                .arg(ids)
                .readonly(),
        )
    }

    /// The XREADGROUP command is a special version of the [`xread`](StreamCommands::xread)
    /// command with support for consumer groups.
    ///
    /// # Return
    /// A collection of (`StreamEntry`)[StreamEntry]
    ///
    /// # See Also
    /// [<https://redis.io/commands/xreadgroup/>](https://redis.io/commands/xreadgroup/)
    fn xreadgroup<R: DeserializeOwned>(
        self,
        group: impl Serialize,
        consumer: impl Serialize,
        options: XReadGroupOptions,
        keys: impl Serialize,
        ids: impl Serialize,
    ) -> PreparedCommand<'a, Self, R> {
        prepare_command(
            self,
            cmd("XREADGROUP")
                .arg("GROUP")
                .arg(group)
                .arg(consumer)
                .arg(options)
                .arg("STREAMS")
                .keys(keys)
                .arg(ids),
        )
    }

    /// This command is exactly like [`xrange`](StreamCommands::xrange),
    /// but with the notable difference of returning the entries in reverse order,
    /// and also taking the start-end range in reverse order
    ///
    /// # Return
    /// A collection of (`StreamEntry`)[StreamEntry]
    ///
    /// # See Also
    /// [<https://redis.io/commands/xrevrange/>](https://redis.io/commands/xrevrange/)
    fn xrevrange<R: DeserializeOwned>(
        self,
        key: impl Serialize,
        end: impl Serialize,
        start: impl Serialize,
        count: Option<usize>,
    ) -> PreparedCommand<'a, Self, R> {
        prepare_command(
            self,
            cmd("XREVRANGE")
                .key(key)
                .arg(end)
                .arg(start)
                .arg(count.map(|c| ("COUNT", c)))
                .readonly(),
        )
    }

    /// XTRIM trims the stream by evicting older entries (entries with lower IDs) if needed.
    ///
    /// # Return
    /// The number of entries deleted from the stream.
    ///
    /// # See Also
    /// [<https://redis.io/commands/xtrim/>](https://redis.io/commands/xtrim/)
    fn xtrim(self, key: impl Serialize, options: XTrimOptions) -> PreparedCommand<'a, Self, usize> {
        prepare_command(self, cmd("XTRIM").key(key).arg(options))
    }
}

/// Consumer group options for the [`xadd`](StreamCommands::xadd) command.
#[derive(Serialize)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub enum ConsumerGroupOptions {
    /// When trimming, removes entries from the stream according to the specified strategy (MAXLEN or MINID),
    /// regardless of whether they are referenced by any consumer groups, but preserves existing references
    /// to these entries in all consumer groups' PEL (Pending Entries List).
    KeepRef,
    /// When trimming, removes entries from the stream according to the specified strategy
    /// and also removes all references to these entries from all consumer groups' PEL.
    DelRef,
    /// When trimming, only removes entries that were read and acknowledged by all consumer groups.
    /// Note that if the number of referenced entries is larger than MAXLEN,
    /// trimming will still stop at the limit.
    Acked,
}

/// Stream Add options for the [`xadd`](StreamCommands::xadd) command.
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XAddOptions<'a> {
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "serialize_flag"
    )]
    nomkstream: bool,
    #[serde(rename = "", skip_serializing_if = "Option::is_none")]
    consumer_group_options: Option<ConsumerGroupOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    idmpauto: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    idmp: Option<(&'a str, &'a str)>,
    #[serde(rename = "", skip_serializing_if = "Option::is_none")]
    trim_options: Option<XTrimOptions<'a>>,
}

impl<'a> XAddOptions<'a> {
    #[must_use]
    pub fn no_mk_stream(mut self) -> Self {
        self.nomkstream = true;
        self
    }

    #[must_use]
    pub fn consumer_group_options(mut self, consumer_group_options: ConsumerGroupOptions) -> Self {
        self.consumer_group_options = Some(consumer_group_options);
        self
    }

    /// Idempotent production in manual mode: the producer supplies both its own
    /// id `pid` and a unique id `iid` for this entry.
    ///
    /// Resending the same `(pid, iid)` pair adds nothing to the stream and
    /// returns the id of the entry recorded the first time. The pair is
    /// remembered for the stream's IDMP duration and capacity, both settable
    /// with [`xcfgset`](StreamCommands::xcfgset).
    ///
    /// Mutually exclusive with [`idmp_auto`](Self::idmp_auto), which this
    /// method cancels.
    #[must_use]
    pub fn idmp(mut self, pid: &'a str, iid: &'a str) -> Self {
        self.idmp = Some((pid, iid));
        self.idmpauto = None;
        self
    }

    /// Idempotent production in automatic mode: the producer supplies only its
    /// own id `pid`, and the server derives the entry's idempotent id from the
    /// entry's field-value pairs.
    ///
    /// Two entries with identical content sent by the same producer are
    /// therefore deduplicated. Slightly slower than
    /// [`idmp`](Self::idmp), which this method cancels.
    #[must_use]
    pub fn idmp_auto(mut self, pid: &'a str) -> Self {
        self.idmpauto = Some(pid);
        self.idmp = None;
        self
    }

    #[must_use]
    pub fn trim_options(mut self, trim_options: XTrimOptions<'a>) -> Self {
        self.trim_options = Some(trim_options);
        self
    }
}

/// Options for the [`xsetid`](StreamCommands::xsetid) command.
#[derive(Default, Serialize)]
pub struct XSetIdOptions {
    #[serde(rename = "ENTRIESADDED", skip_serializing_if = "Option::is_none")]
    entries_added: Option<u64>,
    #[serde(rename = "MAXDELETEDID", skip_serializing_if = "Option::is_none")]
    max_deleted_id: Option<String>,
}

impl XSetIdOptions {
    /// Sets the stream's lifetime count of added entries, which drives the
    /// consumer-group lag computation.
    #[must_use]
    pub fn entries_added(mut self, entries_added: u64) -> Self {
        self.entries_added = Some(entries_added);
        self
    }

    /// Sets the greatest id ever deleted from the stream.
    #[must_use]
    pub fn max_deleted_id(mut self, id: impl Into<String>) -> Self {
        self.max_deleted_id = Some(id.into());
        self
    }
}

/// How [`xnack`](StreamCommands::xnack) adjusts the delivery counter of the
/// released messages.
#[derive(Serialize)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub enum XNackMode {
    /// Decrement the counter by one, undoing the delivery that just failed. For
    /// a graceful shutdown or an internal consumer failure, where the delivery
    /// should not count against the message.
    Silent,
    /// Leave the counter as it is. For when this consumer could not process the
    /// message and it is unclear whether the message or the consumer is at
    /// fault, so another consumer should get a turn.
    Fail,
    /// Set the counter to its maximum, marking the message permanently failed.
    /// For invalid or suspected malicious messages.
    Fatal,
}

/// Options for the [`xnack`](StreamCommands::xnack) command.
///
/// Both options are meant for internal use; a consumer normally leaves them
/// alone and lets the [`XNackMode`] decide.
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XNackOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    retrycount: Option<i64>,
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "serialize_flag"
    )]
    force: bool,
}

impl XNackOptions {
    /// Set the delivery counter to this value, overriding the [`XNackMode`].
    #[must_use]
    pub fn retry_count(mut self, count: i64) -> Self {
        self.retrycount = Some(count);
        self
    }

    /// Create an unowned PEL entry for an id that is not pending yet. The entry
    /// must exist in the stream. Its delivery counter starts at `0`, or at
    /// [`retry_count`](XNackOptions::retry_count), or at the maximum under
    /// [`Fatal`](XNackMode::Fatal).
    #[must_use]
    pub fn force(mut self) -> Self {
        self.force = true;
        self
    }
}

/// Options for the [`xcfgset`](StreamCommands::xcfgset) command.
#[derive(Default, Serialize)]
pub struct XCfgSetOptions {
    #[serde(rename = "IDMP-DURATION", skip_serializing_if = "Option::is_none")]
    idmp_duration: Option<u64>,
    #[serde(rename = "IDMP-MAXSIZE", skip_serializing_if = "Option::is_none")]
    idmp_maxsize: Option<u64>,
}

impl XCfgSetOptions {
    /// How long, in seconds, an idempotent id is retained. Valid range: 1 to
    /// 86400. Defaults to the `stream-idmp-duration` server configuration.
    #[must_use]
    pub fn idmp_duration(mut self, seconds: u64) -> Self {
        self.idmp_duration = Some(seconds);
        self
    }

    /// How many of the most recent idempotent ids are kept per producer. Valid
    /// range: 1 to 10000. Defaults to the `stream-idmp-maxsize` server
    /// configuration. Once the capacity is reached the oldest ids are evicted,
    /// whatever their remaining duration.
    #[must_use]
    pub fn idmp_maxsize(mut self, entries: u64) -> Self {
        self.idmp_maxsize = Some(entries);
        self
    }
}

/// Stream Trim operator for the [`xadd`](StreamCommands::xadd)
/// and [`xtrim`](StreamCommands::xtrim) commands
#[derive(Serialize)]
#[non_exhaustive]
pub enum XTrimOperator {
    /// =
    #[serde(rename = "=")]
    Equal,
    /// ~
    #[serde(rename = "~")]
    Approximately,
}

/// Stream Trim options for the [`xadd`](StreamCommands::xadd)
/// and [`xtrim`](StreamCommands::xtrim) commands
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XTrimOptions<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    maxlen: Option<(Option<XTrimOperator>, i64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    minid: Option<(Option<XTrimOperator>, &'a str)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
    #[serde(rename = "", skip_serializing_if = "Option::is_none")]
    entries_deletion: Option<StreamEntryDeletionPolicy>,
}

impl<'a> XTrimOptions<'a> {
    #[must_use]
    pub fn max_len(operator: impl Into<Option<XTrimOperator>>, threshold: i64) -> Self {
        Self {
            maxlen: Some((operator.into(), threshold)),
            ..Default::default()
        }
    }

    #[must_use]
    pub fn min_id(operator: impl Into<Option<XTrimOperator>>, threshold_id: &'a str) -> Self {
        Self {
            minid: Some((operator.into(), threshold_id)),
            ..Default::default()
        }
    }

    #[must_use]
    pub fn limit(mut self, count: u32) -> Self {
        self.limit = Some(count);
        self
    }

    /// How consumer-group references are handled for the removed entries
    /// (Redis 8.2). Applies to both [`xtrim`](StreamCommands::xtrim) and the
    /// trimming clause of [`xadd`](StreamCommands::xadd).
    #[must_use]
    pub fn entries_deletion(mut self, policy: StreamEntryDeletionPolicy) -> Self {
        self.entries_deletion = Some(policy);
        self
    }
}

/// Controls how consumer-group references are handled when stream entries are
/// removed. Shared by every entry-removing command since Redis 8.2 — here the
/// trimming clause of [`xadd`](StreamCommands::xadd),
/// [`xtrim`](StreamCommands::xtrim), [`xdelex`](StreamCommands::xdelex) and
/// [`xackdel`](StreamCommands::xackdel).
#[derive(Serialize)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub enum StreamEntryDeletionPolicy {
    /// Remove the entry but keep consumer-group references (default, preserves
    /// pre-8.2 behaviour).
    KeepRef,
    /// Remove the entry and all references to it from every consumer group's PEL.
    DelRef,
    /// Only remove entries already acknowledged by all consumer groups.
    Acked,
}

/// Options for the [`xautoclaim`](StreamCommands::xautoclaim) command
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XAutoClaimOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<u32>,
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "serialize_flag"
    )]
    justid: bool,
}

impl XAutoClaimOptions {
    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn just_id(mut self) -> Self {
        self.justid = true;
        self
    }
}

/// Result for the [`xrange`](StreamCommands::xrange) and other associated commands.
#[derive(Deserialize)]
#[serde(bound = "V: DeserializeOwned")]
#[non_exhaustive]
pub struct StreamEntry<V>
where
    V: DeserializeOwned,
{
    /// The stream Id
    pub stream_id: String,
    /// entries with their fields and values in the exact same
    /// order as [`xadd`](StreamCommands::xadd) added them.
    pub items: HashMap<String, V>,
}

/// Result for the [`xautoclaim`](StreamCommands::xautoclaim) command.
#[derive(Deserialize)]
#[serde(bound = "V: DeserializeOwned")]
#[non_exhaustive]
pub struct XAutoClaimResult<V>
where
    V: DeserializeOwned,
{
    /// A stream ID to be used as the `start` argument for
    /// the next call to [`xautoclaim`](StreamCommands::xautoclaim).
    pub start_stream_id: String,
    /// An array containing all the successfully claimed messages in
    /// the same format as [`xrange`](StreamCommands::xrange).
    pub entries: Vec<StreamEntry<V>>,
    /// An array containing message IDs that no longer exist in the stream,
    /// and were deleted from the PEL in which they were found.
    pub deleted_ids: Vec<String>,
}

/// Options for the [`xclaim`](StreamCommands::xclaim) command
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XClaimOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    idle: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retrycount: Option<u32>,
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "serialize_flag"
    )]
    force: bool,
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "serialize_flag"
    )]
    justid: bool,
    #[serde(rename = "LASTID", skip_serializing_if = "Option::is_none")]
    lastid: Option<String>,
}

impl XClaimOptions {
    /// Set the idle time (last time it was delivered) of the message.
    #[must_use]
    pub fn idle_time(mut self, ms: u64) -> Self {
        self.idle = Some(ms);
        self
    }

    ///  This is the same as `idle_time` but instead of a relative amount of milliseconds,
    /// it sets the idle time to a specific Unix time (in milliseconds).
    #[must_use]
    pub fn time(mut self, unix_time_milliseconds: u64) -> Self {
        self.time = Some(unix_time_milliseconds);
        self
    }

    /// Set the retry counter to the specified value.
    #[must_use]
    pub fn retry_count(mut self, count: u32) -> Self {
        self.retrycount = Some(count);
        self
    }

    /// Creates the pending message entry in the PEL
    /// even if certain specified IDs are not already
    /// in the PEL assigned to a different client.
    #[must_use]
    pub fn force(mut self) -> Self {
        self.force = true;
        self
    }

    /// Return just an array of IDs of messages successfully claimed,
    /// without returning the actual message.
    #[must_use]
    pub fn just_id(mut self) -> Self {
        self.justid = true;
        self
    }

    /// Set the consumer group's last delivered id to `id`.
    ///
    /// Meant for a tool rebuilding a consumer group's state; a normal claim has
    /// no reason to move the group's cursor.
    #[must_use]
    pub fn last_id(mut self, id: impl Into<String>) -> Self {
        self.lastid = Some(id.into());
        self
    }
}

/// Options for the [`xgroup_create`](StreamCommands::xgroup_create) command
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XGroupCreateOptions {
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "serialize_flag"
    )]
    mkstream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    entriesread: Option<u32>,
}

impl XGroupCreateOptions {
    /// By default, the XGROUP CREATE command insists that the target stream exists and returns an error when it doesn't.
    ///  However, you can use the optional MKSTREAM subcommand as the last argument after the `id`
    /// to automatically create the stream (with length of 0) if it doesn't exist
    #[must_use]
    pub fn mk_stream(mut self) -> Self {
        self.mkstream = true;
        self
    }

    /// The optional entries_read named argument can be specified to enable consumer group lag tracking for an arbitrary ID.
    /// An arbitrary ID is any ID that isn't the ID of the stream's first entry, its last entry or the zero ("0-0") ID.
    /// This can be useful you know exactly how many entries are between the arbitrary ID (excluding it) and the stream's last entry.
    /// In such cases, the entries_read can be set to the stream's entries_added subtracted with the number of entries.
    #[must_use]
    pub fn entries_read(mut self, entries_read: u32) -> Self {
        self.entriesread = Some(entries_read);
        self
    }
}

/// Result entry for the [`xinfo_consumers`](StreamCommands::xinfo_consumers) command.
#[derive(Deserialize)]
#[non_exhaustive]
pub struct XConsumerInfo {
    /// the consumer's name
    pub name: String,

    /// the number of pending messages for the client,
    /// which are messages that were delivered but are yet to be acknowledged
    pub pending: usize,

    /// the number of milliseconds that have passed
    /// since the consumer last interacted with the server
    #[serde(rename = "idle")]
    pub idle_millis: u64,
}

/// Result entry for the [`xinfo_groups`](StreamCommands::xinfo_groups) command.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub struct XGroupInfo {
    /// the consumer group's name
    pub name: String,

    /// the number of consumers in the group
    pub consumers: usize,

    /// the length of the group's pending entries list (PEL),
    /// which are messages that were delivered but are yet to be acknowledged
    pub pending: usize,

    /// the ID of the last entry delivered the group's consumers
    pub last_delivered_id: String,

    /// the logical "read counter" of the last entry delivered to group's consumers
    pub entries_read: Option<usize>,

    /// the number of entries in the stream that are still waiting to be delivered to the group's consumers,
    /// or a NULL when that number can't be determined.
    pub lag: Option<usize>,
}

/// Options for the [`xinfo_stream`](StreamCommands::xinfo_stream) command
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XInfoStreamOptions {
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "serialize_flag"
    )]
    full: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<u32>,
}

impl XInfoStreamOptions {
    /// The optional FULL modifier provides a more verbose reply.
    #[must_use]
    pub fn full() -> Self {
        Self {
            full: true,
            ..Default::default()
        }
    }

    /// The COUNT option can be used to limit the number of stream and PEL entries that are returned
    /// (The first `count` entries are returned).
    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }
}

/// Stream info returned by the [`xinfo_stream`](StreamCommands::xinfo_stream) command.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub struct XStreamInfo {
    /// the number of entries in the stream (see [`xlen`](StreamCommands::xlen))
    pub length: usize,

    /// the number of keys in the underlying radix data structure
    pub radix_tree_keys: usize,

    /// the number of nodes in the underlying radix data structure
    pub radix_tree_nodes: usize,

    /// the number of consumer groups defined for the stream
    pub groups: usize,

    /// the ID of the least-recently entry that was added to the stream
    pub last_generated_id: String,

    /// the maximal entry ID that was deleted from the stream
    pub max_deleted_entry_id: String,

    /// the count of all entries added to the stream during its lifetime
    pub entries_added: usize,

    /// the ID and field-value tuples of the first entry in the stream
    pub first_entry: StreamEntry<String>,

    /// the ID and field-value tuples of the last entry in the stream
    pub last_entry: StreamEntry<String>,

    pub recorded_first_entry_id: String,

    /// how long, in seconds, an idempotent id is retained
    /// (see [`xcfgset`](StreamCommands::xcfgset))
    #[serde(default)]
    pub idmp_duration: Option<u64>,

    /// how many of the most recent idempotent ids are kept per producer
    /// (see [`xcfgset`](StreamCommands::xcfgset))
    #[serde(default)]
    pub idmp_maxsize: Option<u64>,

    /// the number of producers currently tracked in the stream's IDMP map
    #[serde(default)]
    pub pids_tracked: Option<usize>,

    /// the total number of idempotent ids currently tracked
    #[serde(default)]
    pub iids_tracked: Option<usize>,

    /// the count of entries added with an idempotent id during the stream's lifetime
    #[serde(default)]
    pub iids_added: Option<usize>,

    /// the count of duplicates prevented during the stream's lifetime
    #[serde(default)]
    pub iids_duplicates: Option<usize>,
}

/// Options for the [`xread`](StreamCommands::xread) command
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XReadOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    block: Option<u64>,
}

impl XReadOptions {
    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn block(mut self, milliseconds: u64) -> Self {
        self.block = Some(milliseconds);
        self
    }
}

/// Options for the [`xreadgroup`](StreamCommands::xreadgroup) command
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XReadGroupOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    block: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    claim: Option<u64>,
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "serialize_flag"
    )]
    noack: bool,
}

impl XReadGroupOptions {
    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn block(mut self, milliseconds: u64) -> Self {
        self.block = Some(milliseconds);
        self
    }

    /// When CLAIM min-idle-time is specified, Redis will first try to claim messages which have been pending
    /// for at least min-idle-time milliseconds from the consumer group of each specified stream key.
    /// The pending messages with the highest idle time would be claimed first. Note that the CLAIM min-idle-time
    /// condition may become true for some pending entries during the BLOCK milliseconds period (if specified).
    ///
    /// If there are no such messages, Redis will continue as normal (consume incoming messages).
    ///
    /// CLAIM min-idle-time is ignored if the specified id is not >.
    #[must_use]
    pub fn claim(mut self, min_idle_time: u64) -> Self {
        self.claim = Some(min_idle_time);
        self
    }

    /// The NOACK subcommand can be used to avoid adding the message to the PEL in cases where reliability
    /// is not a requirement and the occasional message loss is acceptable.
    /// This is equivalent to acknowledging the message when it is read.
    /// When used together with CLAIM, NOACK does not apply for retrieved pending entries.
    #[must_use]
    pub fn no_ack(mut self) -> Self {
        self.noack = true;
        self
    }
}

/// Options for the [`xpending_with_options`](StreamCommands::xpending_with_options) command
#[derive(Default, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct XPendingOptions<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    idle: Option<u64>,
    #[serde(rename = "", skip_serializing_if = "Option::is_none")]
    start: Option<&'a str>,
    #[serde(rename = "", skip_serializing_if = "Option::is_none")]
    end: Option<&'a str>,
    #[serde(rename = "", skip_serializing_if = "Option::is_none")]
    count: Option<u32>,
    #[serde(rename = "", skip_serializing_if = "Option::is_none")]
    consumer: Option<&'a str>,
}

impl<'a> XPendingOptions<'a> {
    #[must_use]
    pub fn idle(mut self, min_idle_time: u64) -> Self {
        self.idle = Some(min_idle_time);
        self
    }

    #[must_use]
    pub fn start(mut self, start: &'a str) -> Self {
        self.start = Some(start);
        self
    }

    #[must_use]
    pub fn end(mut self, end: &'a str) -> Self {
        self.end = Some(end);
        self
    }

    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn consumer(mut self, consumer: &'a str) -> Self {
        self.consumer = Some(consumer);
        self
    }
}

/// Result for the [`xpending`](StreamCommands::xpending) command
#[derive(Deserialize)]
#[non_exhaustive]
pub struct XPendingResult {
    pub num_pending_messages: usize,
    /// `None` when the group has no pending entry, which the server reports as
    /// nil rather than as an id.
    pub smallest_id: Option<String>,
    /// `None` under the same condition as
    /// [`smallest_id`](Self::smallest_id).
    pub greatest_id: Option<String>,
    pub consumers: Vec<XPendingConsumer>,
}

/// Customer info result for the [`xpending`](StreamCommands::xpending) command
#[derive(Deserialize)]
#[non_exhaustive]
pub struct XPendingConsumer {
    pub consumer: String,
    pub num_messages: usize,
}

/// Message result for the [`xpending_with_options`](StreamCommands::xpending_with_options) command
#[derive(Deserialize)]
#[non_exhaustive]
pub struct XPendingMessageResult {
    pub message_id: String,
    /// Empty for an entry that has no owner, which is what
    /// [`xnack`](StreamCommands::xnack) leaves behind.
    pub consumer: String,
    /// Milliseconds since the last delivery, or `-1` when the entry has no
    /// delivery to measure from — the state [`xnack`](StreamCommands::xnack)
    /// puts it in, so it is claimable whatever the `min-idle-time`.
    pub elapsed_millis: i64,
    pub times_delivered: usize,
}
