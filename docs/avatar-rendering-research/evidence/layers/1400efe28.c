
undefined8
FUN_1400efe28(longlong param_1,char param_2,char param_3,char param_4,char param_5,char param_6,
             char param_7)

{
  byte bVar1;
  longlong lVar2;
  char cVar3;
  ushort uVar4;
  
  lVar2 = *(longlong *)(param_1 + 8);
  if (lVar2 == 0) {
    return 0;
  }
  if (((param_2 == '\0') || ((param_7 == '\0' && (param_5 == '\0')))) &&
     ((param_3 == '\0' ||
      ((cVar3 = FUN_1400efcb0(), cVar3 != '\0' || ((param_7 == '\0' && (param_5 == '\0')))))))) {
    if ((param_6 == '\0') ||
       (((*(short *)(lVar2 + 0x1a) != 0x1224 && (*(short *)(lVar2 + 0x1a) != 0x1c4e)) &&
        (*(short *)(lVar2 + 0x1a) != 0x1f3c)))) {
      if ((((*(short *)(lVar2 + 0x1a) != 0x1cee) &&
           ((uVar4 = *(short *)(lVar2 + 0x1a) + 0xdf10, 4 < uVar4 ||
            ((0x15U >> (uVar4 & 0x1f) & 1) == 0)))) &&
          ((*(short *)(lVar2 + 0x1a) != 0x20f6 ||
           ((bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x1294), 2 < bVar1 && (bVar1 != 4))))))
         || ((cVar3 = FUN_14027bb60(*(undefined2 *)(lVar2 + 0x16)), cVar3 != '\0' ||
             (((cVar3 = FUN_14027bed4(*(undefined2 *)(lVar2 + 0x16)), cVar3 != '\0' ||
               (param_5 == '\0')) || (param_7 != '\0')))))) {
        lVar2 = *(longlong *)(param_1 + 8);
        if (*(char *)(lVar2 + 0x1294) != '\x02') {
          return 0;
        }
        if (*(float *)(lVar2 + 0x123c) <= 0.0) {
          return 0;
        }
        if (*(char *)(lVar2 + 0x16bc) == '\0') {
          return 0;
        }
        if (param_7 != '\0') {
          return 0;
        }
      }
    }
    else if (((param_7 == '\0') && (param_4 != '\0')) && (param_5 == '\0')) {
      return 0;
    }
  }
  return 1;
}


