
longlong FUN_14028582c(longlong param_1)

{
  longlong lVar1;

  if (*(ulonglong *)(param_1 + 0x18) < 0x3c) {
LAB_14028583a:
    lVar1 = 0;
  }
  else {
    lVar1 = *(longlong *)(param_1 + 0x10);
    if ((*(byte *)(lVar1 + 0x10) & 8) == 0) {
      *(undefined4 *)(lVar1 + 0x38) = 0;
    }
    else if (*(ulonglong *)(param_1 + 0x18) < (ulonglong)*(uint *)(lVar1 + 0x38) + 0x3c) {
      FUN_1400999a8("Packet too small for extended packet to be valid");
      FUN_1400999a8("Sizeof float is %d.  TankUpdatePacket size: %d",4,0x38);
      goto LAB_14028583a;
    }
    lVar1 = lVar1 + 4;
  }
  return lVar1;
}
