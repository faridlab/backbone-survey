-- Down: drop the declared rule constraints for survey module
ALTER TABLE IF EXISTS survey.survey_user_input_predefined_questions DROP CONSTRAINT IF EXISTS ck_survey_user_input_predefined_questions_qu_1b09a44a__required;
ALTER TABLE IF EXISTS survey.survey_user_input_predefined_questions DROP CONSTRAINT IF EXISTS ck_survey_user_input_predefined_questions_us_532b13f2__required;
DO $$
BEGIN
    IF to_regclass('survey.uq_survey_user_input_predefined_questions_question_id__unique') IS NOT NULL AND to_regclass('survey.idx_survey_user_input_predefined_questions_user_input__6d81f18d') IS NULL THEN
        ALTER INDEX survey.uq_survey_user_input_predefined_questions_question_id__unique RENAME TO idx_survey_user_input_predefined_questions_user_input__6d81f18d;
    END IF;
END $$;

ALTER TABLE IF EXISTS survey.survey_user_input_lines DROP CONSTRAINT IF EXISTS ck_survey_user_input_lines_question_id_required__required;
ALTER TABLE IF EXISTS survey.survey_user_input_lines DROP CONSTRAINT IF EXISTS ck_survey_user_input_lines_user_input_id_required__required;
ALTER TABLE IF EXISTS survey.survey_user_inputs DROP CONSTRAINT IF EXISTS ck_survey_user_inputs_wire_identity_key_max_length__max_length;
ALTER TABLE IF EXISTS survey.survey_user_inputs DROP CONSTRAINT IF EXISTS ck_survey_user_inputs_nickname_max_length__max_length;
ALTER TABLE IF EXISTS survey.survey_user_inputs DROP CONSTRAINT IF EXISTS ck_survey_user_inputs_email_max_length__max_length;
ALTER TABLE IF EXISTS survey.survey_user_inputs DROP CONSTRAINT IF EXISTS ck_survey_user_inputs_invite_token_max_length__max_length;
ALTER TABLE IF EXISTS survey.survey_user_inputs DROP CONSTRAINT IF EXISTS ck_survey_user_inputs_token_nonce_max_length__max_length;
ALTER TABLE IF EXISTS survey.survey_user_inputs DROP CONSTRAINT IF EXISTS ck_survey_user_inputs_token_nonce_required__required;
ALTER TABLE IF EXISTS survey.survey_user_inputs DROP CONSTRAINT IF EXISTS ck_survey_user_inputs_survey_id_required__required;
DO $$
BEGIN
    IF to_regclass('survey.uq_survey_survey_langs_lang_id__unique') IS NOT NULL AND to_regclass('survey.idx_survey_survey_langs_survey_id_lang_id') IS NULL THEN
        ALTER INDEX survey.uq_survey_survey_langs_lang_id__unique RENAME TO idx_survey_survey_langs_survey_id_lang_id;
    END IF;
END $$;

DO $$
BEGIN
    IF to_regclass('survey.uq_survey_survey_restrict_users_user_id__unique') IS NOT NULL AND to_regclass('survey.idx_survey_survey_restrict_users_survey_id_user_id') IS NULL THEN
        ALTER INDEX survey.uq_survey_survey_restrict_users_user_id__unique RENAME TO idx_survey_survey_restrict_users_survey_id_user_id;
    END IF;
END $$;

ALTER TABLE IF EXISTS survey.survey_surveys DROP CONSTRAINT IF EXISTS ck_survey_surveys_session_code_max_length__max_length;
ALTER TABLE IF EXISTS survey.survey_surveys DROP CONSTRAINT IF EXISTS ck_survey_surveys_certification_badge_key__52a01532__max_length;
ALTER TABLE IF EXISTS survey.survey_surveys DROP CONSTRAINT IF EXISTS ck_survey_surveys_access_token_required__required;
ALTER TABLE IF EXISTS survey.survey_surveys DROP CONSTRAINT IF EXISTS ck_survey_surveys_title_max_length__max_length;
ALTER TABLE IF EXISTS survey.survey_surveys DROP CONSTRAINT IF EXISTS ck_survey_surveys_title_required__required;
DO $$
BEGIN
    IF to_regclass('survey.uq_survey_surveys_certification_badge_key__unique') IS NOT NULL AND to_regclass('survey.idx_survey_surveys_certification_badge_key') IS NULL THEN
        ALTER INDEX survey.uq_survey_surveys_certification_badge_key__unique RENAME TO idx_survey_surveys_certification_badge_key;
    END IF;
END $$;

DO $$
BEGIN
    IF to_regclass('survey.uq_survey_surveys_session_code__unique') IS NOT NULL AND to_regclass('survey.idx_survey_surveys_session_code') IS NULL THEN
        ALTER INDEX survey.uq_survey_surveys_session_code__unique RENAME TO idx_survey_surveys_session_code;
    END IF;
END $$;

DO $$
BEGIN
    IF to_regclass('survey.uq_survey_surveys_access_token__unique') IS NOT NULL AND to_regclass('survey.idx_survey_surveys_access_token') IS NULL THEN
        ALTER INDEX survey.uq_survey_surveys_access_token__unique RENAME TO idx_survey_surveys_access_token;
    END IF;
END $$;

ALTER TABLE IF EXISTS survey.survey_question_triggering_answers DROP CONSTRAINT IF EXISTS ck_survey_question_triggering_answers_sugges_1ae38678__required;
ALTER TABLE IF EXISTS survey.survey_question_triggering_answers DROP CONSTRAINT IF EXISTS ck_survey_question_triggering_answers_questi_80e268a2__required;
DO $$
BEGIN
    IF to_regclass('survey.uq_survey_question_triggering_answers_suggeste_1e065ba0__unique') IS NOT NULL AND to_regclass('survey.idx_survey_question_triggering_answers_question_id_sug_cf52bdcb') IS NULL THEN
        ALTER INDEX survey.uq_survey_question_triggering_answers_suggeste_1e065ba0__unique RENAME TO idx_survey_question_triggering_answers_question_id_sug_cf52bdcb;
    END IF;
END $$;

ALTER TABLE IF EXISTS survey.survey_questions DROP CONSTRAINT IF EXISTS ck_survey_questions_title_max_length__max_length;
ALTER TABLE IF EXISTS survey.survey_questions DROP CONSTRAINT IF EXISTS ck_survey_questions_title_required__required;
ALTER TABLE IF EXISTS survey.survey_questions DROP CONSTRAINT IF EXISTS ck_survey_questions_survey_id_required__required;
