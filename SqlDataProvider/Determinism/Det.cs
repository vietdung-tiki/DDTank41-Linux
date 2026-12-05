using System;

namespace SqlDataProvider.Determinism
{
    /// <summary>
    /// Hooks for deterministic replay of a battle (tools/FightHarness, docs/rust/fight-harness.md).
    /// All three are null in production, and then every member below behaves exactly like the code it replaced
    /// (<c>new Random()</c>, <c>DateTime.Now</c>, <c>Stopwatch</c> ticks, <c>Convert.ToDateTime("hh:mm:ss")</c>).
    /// </summary>
    public static class Det
    {
        /// <summary>Set by the harness to <c>new Random(seed)</c> (the .NET Net5Compat seeded generator).</summary>
        public static Random SharedRandom;

        /// <summary>Virtual millisecond clock (replaces TickHelper's Stopwatch value).</summary>
        public static Func<long> TickSource;

        /// <summary>Virtual wall time (replaces DateTime.Now).</summary>
        public static Func<DateTime> NowSource;

        public static bool Enabled => SharedRandom != null;

        public static DateTime Now => NowSource != null ? NowSource() : DateTime.Now;

        /// <summary>
        /// Replaces <c>Convert.ToDateTime(timeOfDay)</c>, which puts the time on the real today; with a virtual
        /// clock it is put on the virtual today instead.
        /// </summary>
        public static DateTime TodayAt(string timeOfDay)
        {
            DateTime parsed = Convert.ToDateTime(timeOfDay);
            return NowSource != null ? NowSource().Date + parsed.TimeOfDay : parsed;
        }

        /// <summary>Replaces every <c>new Random()</c> in the battle code.</summary>
        public static Random NewRandom() => Enabled ? new SharedProxy() : new Random();

        /// <summary>
        /// Delegates every draw to <see cref="SharedRandom"/> as it is at call time, so objects built before the
        /// harness seeds (manager ThreadSafeRandoms) still follow the seed.
        /// </summary>
        private sealed class SharedProxy : Random
        {
            private static Random S => SharedRandom ?? throw new InvalidOperationException("Det.SharedRandom is not set");

            public override int Next() => S.Next();

            public override int Next(int maxValue) => S.Next(maxValue);

            public override int Next(int minValue, int maxValue) => S.Next(minValue, maxValue);

            public override double NextDouble() => S.NextDouble();

            public override void NextBytes(byte[] buffer) => S.NextBytes(buffer);

            public override void NextBytes(Span<byte> buffer) => S.NextBytes(buffer);

            public override long NextInt64() => S.NextInt64();

            public override long NextInt64(long maxValue) => S.NextInt64(maxValue);

            public override long NextInt64(long minValue, long maxValue) => S.NextInt64(minValue, maxValue);

            public override float NextSingle() => S.NextSingle();

            protected override double Sample() => S.NextDouble();
        }
    }
}
