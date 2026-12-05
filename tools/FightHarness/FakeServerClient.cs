using System;
using System.Reflection;
using System.Security.Cryptography;
using Fighting.Server;
using Game.Base;
using Game.Base.Packets;

namespace FightHarness
{
    /// <summary>
    /// The real <see cref="ServerClient"/> (Road connection handler of Fighting.Server) with the socket replaced:
    /// every packet Fighting sends is captured instead of written to a socket, and input bytes are fed to the same
    /// receive path a socket read uses (BaseClient.OnRecv -> StreamProcessor.ReceiveBytes -> ServerClient.OnRecvPacket).
    /// </summary>
    public sealed class FakeServerClient : ServerClient
    {
        private static readonly FieldInfo IsConnectedField =
            typeof(BaseClient).GetField("m_isConnected", BindingFlags.Instance | BindingFlags.NonPublic);

        private static readonly FieldInfo RsaField =
            typeof(ServerClient).GetField("rsacryptoServiceProvider_0", BindingFlags.Instance | BindingFlags.NonPublic);

        private readonly Harness m_harness;

        public int Conn { get; }

        public FakeServerClient(int conn, Harness harness)
            : base(null)
        {
            Conn = conn;
            m_harness = harness;
        }

        /// <summary>
        /// What ServerClient.OnConnect does (mark connected, create the RSA key, send code 0), except that the RSA key
        /// is the harness's fixed key instead of a fresh random one, so the trace is reproducible.
        /// </summary>
        public void FakeConnect(RSACryptoServiceProvider rsa)
        {
            IsConnectedField.SetValue(this, 1);
            RsaField.SetValue(this, rsa);
            RSAParameters p = rsa.ExportParameters(includePrivateParameters: false);
            SendRSAKey(p.Modulus, p.Exponent);
        }

        /// <summary>Bytes arriving from Road, exactly as a socket read would deliver them.</summary>
        public void Receive(byte[] bytes)
        {
            Array.Copy(bytes, 0, PacketBuf, PacketBufSize, bytes.Length);
            OnRecv(bytes.Length);
        }

        /// <summary>
        /// StreamProcessor.SendTCP calls WriteHeader and then copies [0, Length) to the socket; do the same into the trace.
        /// </summary>
        public override void SendTCP(GSPacketIn pkg)
        {
            if (pkg == null)
            {
                return;
            }
            pkg.WriteHeader();
            pkg.Offset = 0;
            byte[] bytes = new byte[pkg.Length];
            Array.Copy(pkg.Buffer, bytes, pkg.Length);
            m_harness.CaptureOut(Conn, bytes);
        }
    }
}
