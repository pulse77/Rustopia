
void FUN_1400b7360(longlong param_1,longlong param_2)

{
  undefined2 uVar1;
  short sVar2;
  longlong lVar3;
  undefined8 uVar4;
  int *piVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined1 local_res8 [8];
  undefined1 local_res18 [8];

  if (*(char *)(param_1 + 0x1266) == '\0') {
    sVar2 = *(short *)(param_1 + 0x1a);
    if (sVar2 == 0x17de) {
      lVar3 = FUN_1401b4b9c();
      uVar4 = FUN_14028f920(param_2,local_res8);
      uVar7 = 0x40;
    }
    else if (*(short *)(param_1 + 0x20) == 0x1c18) {
      DAT_14040a878 = DAT_14040a878 + 68213.0;
      lVar3 = FUN_1401b4b9c();
      uVar4 = FUN_14028f920(param_2,local_res8);
      uVar7 = 0x79;
    }
    else {
      if (sVar2 == 0x1ee8) {
        lVar3 = FUN_1401b4b9c();
        FUN_14019a410(lVar3 + 200,0x111,(float)*(byte *)(param_2 + 10) * 32.0 + 16.0,
                      (float)*(byte *)(param_2 + 0xb) * 32.0 + 16.0,0,0x40000000,0,0);
        return;
      }
      if (sVar2 == 0x1b84) {
        lVar3 = FUN_1401b4b9c();
        uVar4 = FUN_14028f920(param_2,local_res8);
        uVar7 = 0x68;
      }
      else if (sVar2 == 0x1de2) {
        lVar3 = FUN_1401b4b9c();
        uVar4 = FUN_14028f920(param_2,local_res8);
        uVar7 = 0xb1;
      }
      else {
        if (sVar2 == 0x20f6) {
          lVar3 = FUN_1401b4b9c();
          uVar4 = FUN_14028f920(param_2,local_res8);
          FUN_14019c228(lVar3 + 200,0xf6,uVar4);
          DAT_14040a878 = DAT_14040a878 + 6.0;
          return;
        }
        if (sVar2 == 0x20f0) {
          if (DAT_14040a878 < 3.66005) {
            DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
          }
          lVar3 = FUN_1401b4b9c();
          uVar4 = FUN_14028f920(param_2,local_res8);
          uVar7 = 0xf8;
        }
        else if (sVar2 == 0x20f4) {
          DAT_14040a878 = DAT_14040a878 + 71388.4;
          lVar3 = FUN_1401b4b9c();
          uVar4 = FUN_14028f920(param_2,local_res8);
          uVar7 = 0xf7;
        }
        else if (sVar2 == 0x20f2) {
          lVar3 = FUN_1401b4b9c();
          uVar4 = FUN_14028f920(param_2,local_res8);
          uVar7 = 0xf9;
        }
        else {
          if ((*(short *)(param_1 + 0x18) + 0xe316U & 0xfffd) != 0) {
            uVar1 = FUN_140292ca0(param_2);
            uVar4 = FUN_1400a20d8();
            piVar5 = (int *)FUN_140278860(uVar4,uVar1);
            if ((piVar5 != (int *)0x0) && (piVar5[1] == 0x23)) {
              if (*piVar5 == 0x344) {
                lVar3 = 3;
                do {
                  lVar6 = FUN_1401b4b9c();
                  FUN_14028f920(param_2,local_res8);
                  FUN_14008c444(0,3);
                  FUN_14008c478(0,0x43b40000);
                  FUN_14028f920(param_2,local_res18);
                  FUN_14019a410(lVar6 + 200,0x29);
                  lVar3 = lVar3 + -1;
                } while (lVar3 != 0);
                return;
              }
              DAT_14040a874 = DAT_14040a874 + 1;
              lVar3 = 4;
              do {
                lVar6 = FUN_1401b4b9c();
                FUN_14028f920(param_2,local_res8);
                FUN_14028f920(param_2,local_res18);
                FUN_14019a410(lVar6 + 200,0x18);
                lVar3 = lVar3 + -1;
              } while (lVar3 != 0);
              return;
            }
            sVar2 = FUN_140292ca0(param_2);
            if ((sVar2 == 0x18fe) && ((*(byte *)(param_2 + 8) >> 6 & 1) == 0)) {
              DAT_14040a878 = DAT_14040a878 + 172205.0;
              return;
            }
            lVar3 = FUN_1401b4b9c();
            FUN_14019a410(lVar3 + 200,1,(float)*(byte *)(param_2 + 10) * 32.0 + 16.0,
                          (float)*(byte *)(param_2 + 0xb) * 32.0 + 16.0,0,0x40000000,0,0);
            DAT_14040a878 = DAT_14040a878 + 31634.9;
            return;
          }
          lVar3 = FUN_1401b4b9c();
          uVar4 = FUN_14028f920(param_2,local_res8);
          FUN_14019c228(lVar3 + 200,0xa1,uVar4);
          DAT_14040a878 = DAT_14040a878 + 0.0;
          lVar3 = FUN_1401b4b9c();
          uVar4 = FUN_14028f920(param_2,local_res8);
          uVar7 = 0xa1;
        }
      }
    }
    FUN_14019c228(lVar3 + 200,uVar7,uVar4);
  }
  return;
}
