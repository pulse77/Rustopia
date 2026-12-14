ulonglong FUN_14029b1e0(longlong param_1,undefined8 param_2)

{
  ulonglong uVar1;
  
  uVar1 = *(ulonglong *)(param_1 + 0x138);
  if ((uVar1 != 0) && (*(longlong *)(uVar1 + 0x28) != 0)) {
    uVar1 = FUN_1402972f0(*(longlong *)(uVar1 + 0x28),param_2,0);
    return uVar1;
  }
  return uVar1 & 0xffffffffffffff00;
}
