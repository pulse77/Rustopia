
void FUN_1400b66f4(longlong param_1,longlong param_2)

{
  uint uVar1;
  undefined2 uVar2;
  short sVar3;
  ushort uVar4;
  undefined4 uVar5;
  longlong lVar6;
  undefined8 uVar7;
  float *pfVar8;
  longlong lVar9;
  longlong lVar10;
  int iVar11;
  float fVar12;
  float fVar13;
  float local_res8;
  float local_resc;
  undefined1 local_res18 [16];
  float local_b8;
  float local_b4;
  undefined1 local_a8 [16];
  undefined8 local_98;
  undefined8 local_90;

  iVar11 = 0;
  if ((*(char *)(param_1 + 0x1266) == '\0') &&
     ((*(short *)(param_2 + 6) != 0 || (*(short *)(param_2 + 4) != 0)))) {
    sVar3 = *(short *)(param_1 + 0x1a);
    if (sVar3 == 0x17de) {
      lVar6 = FUN_1401b4b9c();
      uVar7 = FUN_14028f920(param_2,&local_res8);
      FUN_14019c228(lVar6 + 200,4,uVar7);
      lVar6 = FUN_1401b4b9c();
      uVar7 = FUN_14028f920(param_2,&local_res8);
      FUN_14019c228(lVar6 + 200,0x41,uVar7);
      lVar6 = FUN_1401b4b9c();
      uVar7 = FUN_14028f920(param_2,&local_res8);
      FUN_14019c228(lVar6 + 200,0x42,uVar7);
      DAT_14040a878 = DAT_14040a878 + 9.0;
    }
    else if (*(short *)(param_1 + 0x20) == 0x1c18) {
      DAT_14040a878 = DAT_14040a878 + 244003.0;
      lVar6 = FUN_1401b4b9c();
      uVar7 = FUN_14028f920(param_2,&local_res8);
      FUN_14019c228(lVar6 + 200,0x7a,uVar7);
      DAT_14040a874 = DAT_14040a874 + 0x36;
    }
    else if (sVar3 == 0x1de2) {
      if (DAT_14040a878 < 166.197) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      FUN_14028f920(param_2,&local_res8);
      local_b8 = local_res8;
      local_b4 = local_resc;
      lVar6 = FUN_1401b4b9c();
      FUN_14019c228(lVar6 + 200,0xb4,&local_b8);
      local_b8 = local_res8;
      local_b4 = local_resc;
      lVar6 = FUN_1401b4b9c();
      FUN_14019c228(lVar6 + 200,0xb2,&local_b8);
      local_b8 = local_res8;
      local_b4 = local_resc;
      lVar6 = FUN_1401b4b9c();
      FUN_14019c228(lVar6 + 200,0xb3,&local_b8);
      local_90 = 0xf;
      DAT_14040a874 = DAT_14040a874 + 0x20;
      local_98 = 0;
      local_a8[0] = 0;
      FUN_140004e60(local_a8,"audio/thunderclap.wav",0x15);
      FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_a8);
    }
    else {
      if (sVar3 == 0x1b84) {
        lVar6 = FUN_1401b4b9c();
        uVar7 = FUN_14028f920(param_2,&local_res8);
        FUN_14019c228(lVar6 + 200,0x6b,uVar7);
        lVar6 = FUN_1401b4b9c();
        uVar7 = FUN_14028f920(param_2,&local_res8);
        FUN_14019c228(lVar6 + 200,0x69,uVar7);
        lVar6 = FUN_1401b4b9c();
        pfVar8 = (float *)FUN_14028f920(param_2,&local_res8);
        lVar6 = lVar6 + 200;
        uVar7 = 0x6a;
      }
      else if ((sVar3 == 0x1cee) || ((*(short *)(param_1 + 0x18) + 0xe316U & 0xfffd) == 0)) {
        lVar6 = FUN_1401b4b9c();
        lVar6 = lVar6 + 200;
        uVar7 = FUN_14028f920(param_2,&local_res8);
        uVar5 = FUN_14019c228(lVar6,0x90,uVar7);
        lVar9 = FUN_14019c8c8(lVar6,uVar5);
        if (lVar9 != 0) {
          *(undefined4 *)(lVar9 + 0x58) = 0x3f000000;
          *(undefined4 *)(lVar9 + 0x5c) = 0x3f000000;
        }
        uVar7 = FUN_14028f920(param_2,&local_res8);
        FUN_14019c228(lVar6,0x91,uVar7);
        pfVar8 = (float *)FUN_14028f920(param_2,&local_res8);
        uVar7 = 0x92;
      }
      else {
        if ((sVar3 != 0x1da2) && (sVar3 != 0x1f04)) {
          if (*(short *)(param_1 + 0x16) == 0x1f0e) {
            if (DAT_14040a878 < 31.123) {
              DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
            }
            lVar6 = FUN_1401b4b9c();
            DAT_14040a874 = DAT_14040a874 + 0x1c;
            FUN_14028f920(param_2,&local_res8);
            if (DAT_14040a878 < 180.602) {
              DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
            }
            do {
              FUN_14008c478();
              FUN_14008c478(local_resc - 16.0,local_resc + 16.0);
              FUN_14008c478(local_res8 - 16.0,local_res8 + 16.0);
              FUN_14019a410(lVar6 + 200,0x10d);
              iVar11 = iVar11 + 1;
            } while (iVar11 < 8);
            return;
          }
          if (*(short *)(param_1 + 0x10) == 0x20b4) {
            lVar6 = FUN_1401b4b9c();
            FUN_14028f920(param_2,&local_res8);
            DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
            do {
              FUN_14008c478();
              FUN_14008c478(local_resc - 16.0,local_resc + 16.0);
              FUN_14008c478(local_res8 - 16.0,local_res8 + 16.0);
              FUN_14019a410(lVar6 + 200,0x11e);
              iVar11 = iVar11 + 1;
            } while (iVar11 < 8);
            return;
          }
          if (sVar3 == 0x18a8) {
            DAT_14040a878 = DAT_14040a878 + 278942.0;
            local_res8 = (float)*(byte *)(param_2 + 10) * 32.0 + 16.0;
            DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
            local_resc = (float)*(byte *)(param_2 + 0xb) * 32.0 + 16.0;
            FUN_1400d063c(&local_res8,*(float *)(param_1 + 0x1248) - *(float *)(param_1 + 0x1240),
                          *(float *)(param_1 + 0x124c) - *(float *)(param_1 + 0x1244),0x10);
            return;
          }
          if (sVar3 == 0x1ee8) {
            lVar6 = FUN_1401b4b9c();
            uVar7 = 0x111;
          }
          else {
            lVar6 = FUN_1401b4b9c();
            FUN_14019a410(lVar6 + 200,1,(float)*(byte *)(param_2 + 10) * 32.0 + 16.0,
                          (float)*(byte *)(param_2 + 0xb) * 32.0 + 16.0,0,0x40000000,0,0);
            if (DAT_14040a878 < 20.6042) {
              DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
            }
            uVar2 = FUN_140292ca0(param_2);
            uVar7 = FUN_1400a20d8();
            lVar6 = FUN_140278860(uVar7,uVar2);
            if ((lVar6 != 0) && (*(int *)(lVar6 + 4) == 0x23)) {
              lVar6 = 0x20;
              do {
                lVar9 = FUN_1401b4b9c();
                FUN_14028f920(param_2,&local_res8);
                FUN_14028f920(param_2,local_res18);
                FUN_14019a410(lVar9 + 200,0x18);
                lVar6 = lVar6 + -1;
              } while (lVar6 != 0);
              DAT_14040a874 = DAT_14040a874 + 1;
              return;
            }
            if ((*(short *)(param_1 + 0x1a) != 0x752) && (*(short *)(param_1 + 0x1c) != 0x20ae)) {
              if (*(short *)(param_1 + 0x1a) != 0x12e8) {
                return;
              }
              sVar3 = FUN_140292ca0(param_2);
              if (sVar3 == 0) {
                if (DAT_14040a878 < 123.429) {
                  DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
                }
                uVar4 = *(ushort *)(param_2 + 6);
                lVar6 = FUN_1400a20d8();
                iVar11 = *(int *)((ulonglong)uVar4 * 0x378 + *(longlong *)(lVar6 + 8));
                lVar9 = FUN_1400a20d8();
                lVar6 = (longlong)(iVar11 + 1);
              }
              else {
                uVar4 = FUN_140292ca0(param_2);
                lVar9 = FUN_1400a20d8();
                lVar6 = (ulonglong)uVar4 + 1;
              }
              lVar6 = lVar6 * 0x378 + *(longlong *)(lVar9 + 8);
              if (lVar6 == 0) {
                return;
              }
              uVar1 = *(uint *)(lVar6 + 0xc4);
              DAT_14040a878 = DAT_14040a878 + 124406.0;
              lVar6 = 6;
              do {
                DAT_14040a878 = DAT_14040a878 + 6.0;
                fVar12 = (float)FUN_14008c478();
                fVar13 = (float)FUN_14008c478();
                pfVar8 = (float *)FUN_14028f920(param_2,&local_res8);
                local_b4 = fVar12 + pfVar8[1];
                local_b8 = fVar13 + *pfVar8;
                lVar9 = FUN_1401b4b9c();
                iVar11 = FUN_14019c228(lVar9 + 200,5,&local_b8);
                lVar9 = FUN_1401b4b9c();
                lVar10 = (longlong)iVar11 * 0x1c8;
                lVar9 = *(longlong *)(lVar9 + 0xe8);
                *(float *)(lVar10 + 0x40 + lVar9) = (float)(uVar1 >> 8 & 0xff) / 255.0;
                *(float *)(lVar10 + 0x44 + lVar9) = (float)(uVar1 >> 0x10 & 0xff) / 255.0;
                *(float *)(lVar10 + 0x48 + lVar9) = (float)(uVar1 >> 0x18) / 255.0;
                lVar6 = lVar6 + -1;
              } while (lVar6 != 0);
              return;
            }
            sVar3 = FUN_140292ca0(param_2);
            if (sVar3 == 0) {
              lVar6 = FUN_1401b4b9c();
              FUN_14028f920(param_2,&local_res8);
            }
            else {
              lVar6 = FUN_1401b4b9c();
              FUN_14028f920(param_2,&local_res8);
              FUN_140292ca0(param_2);
            }
            FUN_14028f920(param_2,local_res18);
            uVar7 = 0x61;
          }
          FUN_14019a410(lVar6 + 200,uVar7);
          return;
        }
        lVar6 = FUN_1401b4b9c();
        FUN_14028f920(param_2,&local_res8);
        local_b8 = local_res8;
        local_b4 = local_resc;
        FUN_14019c228(lVar6 + 200,0xac,&local_b8);
        if (DAT_14040a878 < 122.937) {
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
        }
        pfVar8 = &local_b8;
        lVar6 = lVar6 + 200;
        local_b8 = local_res8;
        uVar7 = 0xad;
        local_b4 = local_resc;
      }
      FUN_14019c228(lVar6,uVar7,pfVar8);
    }
  }
  return;
}
