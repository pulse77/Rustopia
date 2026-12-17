void FUN_140244e70(longlong param_1)

{
  undefined1 local_28 [16];
  undefined8 local_18;
  undefined8 local_10;
  
  local_18 = 0;
  local_10 = 0xf;
  local_28[0] = 0;
  FUN_140004e60(local_28,"audio/ouch.wav",0xe);
  FUN_1402448a4(param_1,local_28);
  if (*(longlong *)(param_1 + 0x1c8) == 0) {
    *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x10000;
  }
  FUN_1400b6114(param_1 + 0x3c8,1);
  return;
}
