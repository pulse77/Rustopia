void FUN_1409b8f00(longlong param_1,int param_2)

{
  longlong lVar1;
  longlong lVar2;
  
  if (*(char *)(param_1 + 0x2620) != '\n') {
    *(int *)(param_1 + 0x2674) = param_2;
    *(undefined1 *)(param_1 + 0x2620) = 7;
    *(undefined4 *)(param_1 + 0x2678) = 0;
    if (param_2 == 1) {
      FUN_1409dadf0(param_1,400,0x8080ffff);
      if (*(char *)(param_1 + 0x2550) == '\0') {
        lVar2 = 8;
        do {
          lVar1 = FUN_140a61fc0();
          FUN_140fa71e0(lVar1 + 400,9,*(undefined4 *)(param_1 + 0x2518),
                        (*(float *)(param_1 + 0x2534) + *(float *)(param_1 + 0x252c)) * 0.5,0,
                        0x3f800000,0,0);
          lVar2 = lVar2 + -1;
        } while (lVar2 != 0);
        return;
      }
    }
    else {
      FUN_1409dadf0(param_1,400,0x8080ffff);
    }
  }
  return;
}
