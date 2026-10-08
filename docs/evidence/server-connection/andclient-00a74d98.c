
/* ENetClient::Init(std::string, int, std::string) */

undefined8 __thiscall
ENetClient::Init(ENetClient *this,undefined8 *param_2,undefined4 param_3,undefined8 param_4)

{
  int iVar1;
  undefined4 uVar2;
  long lVar3;
  char *pcVar4;

  this[0x10d] = (ENetClient)0x0;
  FUN_010f16e8(this + 0x100);
  *(undefined4 *)(this + 0x108) = param_3;
  FUN_010f16e8(this + 0x118,param_4);
  if (*(long *)(this + 0xe0) != 0) {
    enet_host_destroy();
    *(undefined8 *)(this + 0xe0) = 0;
  }
  *(undefined4 *)(this + 0xfc) = 0;
  lVar3 = enet_host_create(0,1,2,0,0);
  *(long *)(this + 0xe0) = lVar3;
  if (lVar3 == 0) {
    pcVar4 = "An error occurred while trying to create an ENet client host.";
  }
  else {
    *(code **)(lVar3 + 0xaa0) = enet_crc32;
    enet_host_compress_with_range_coder();
    enet_address_set_host(this + 0xa8,*param_2);
    *(short *)(this + 0xbc) = (short)param_3;
    lVar3 = enet_host_connect(*(undefined8 *)(this + 0xe0),this + 0xa8,2,0);
    *(long *)(this + 0xe8) = lVar3;
    if (lVar3 != 0) {
      enet_host_flush(*(undefined8 *)(this + 0xe0));
      iVar1 = GetTick(0);
      *(int *)(this + 0xf0) = iVar1 + 10000;
      uVar2 = GetTick(0);
      *(undefined4 *)(this + 0xf4) = uVar2;
      lVar3 = GetApp();
      *(undefined4 *)(lVar3 + 0x114c) = *(undefined4 *)(this + 0xf4);
      *(undefined4 *)(this + 0xf8) = 1;
      return 1;
    }
    pcVar4 = "No available peers for initiating an ENet connection.";
  }
  LogMsg(pcVar4);
                    /* catch() { ... } // from try @ 00a750a0 with catch @ 00a74eb4 */
  return 0;
}
