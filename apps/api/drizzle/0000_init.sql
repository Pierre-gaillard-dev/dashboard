CREATE TYPE "public"."session_platform" AS ENUM('web', 'android', 'ubuntu');--> statement-breakpoint
CREATE TYPE "public"."project_bloc_kind" AS ENUM('text', 'carousel', 'demo', 'video');--> statement-breakpoint
CREATE TYPE "public"."status_category" AS ENUM('todo', 'in_progress', 'done');--> statement-breakpoint
CREATE TYPE "public"."ticket_priority" AS ENUM('low', 'medium', 'high', 'urgent');--> statement-breakpoint
CREATE TYPE "public"."diagram_source" AS ENUM('github', 'database');--> statement-breakpoint
CREATE TYPE "public"."diagram_type" AS ENUM('dbml', 'freeform');--> statement-breakpoint
CREATE TABLE "language" (
	"code" varchar(10) PRIMARY KEY NOT NULL,
	"name" varchar(100) NOT NULL,
	CONSTRAINT "language_name_unique" UNIQUE("name")
);
--> statement-breakpoint
CREATE TABLE "session" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"token_hash" varchar(255) NOT NULL,
	"platform" "session_platform" NOT NULL,
	"device_name" varchar(255),
	"created_at" timestamp with time zone DEFAULT now() NOT NULL,
	"last_used_at" timestamp with time zone,
	"expires_at" timestamp with time zone NOT NULL,
	"revoked_at" timestamp with time zone,
	CONSTRAINT "session_tokenHash_unique" UNIQUE("token_hash")
);
--> statement-breakpoint
CREATE TABLE "project" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"cover_url" varchar(2048),
	"github_url" varchar(2048),
	"prod_url" varchar(2048),
	"is_public" boolean DEFAULT false NOT NULL,
	"is_featured" boolean DEFAULT false NOT NULL,
	"position" integer NOT NULL,
	"start_date" date,
	"end_date" date,
	"created_at" timestamp with time zone DEFAULT now() NOT NULL,
	"updated_at" timestamp with time zone DEFAULT now() NOT NULL
);
--> statement-breakpoint
CREATE TABLE "project_bloc" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"position" integer NOT NULL,
	"kind" "project_bloc_kind" NOT NULL,
	"integration_url" varchar(2048),
	"project_id" uuid NOT NULL,
	"created_at" timestamp with time zone DEFAULT now() NOT NULL,
	"updated_at" timestamp with time zone DEFAULT now() NOT NULL,
	CONSTRAINT "project_bloc_projectId_position_unique" UNIQUE("project_id","position")
);
--> statement-breakpoint
CREATE TABLE "project_stack" (
	"project_id" uuid NOT NULL,
	"stack_id" uuid NOT NULL,
	CONSTRAINT "project_stack_project_id_stack_id_pk" PRIMARY KEY("project_id","stack_id")
);
--> statement-breakpoint
CREATE TABLE "stack" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"title" varchar(100) NOT NULL,
	"slug" varchar(120) NOT NULL,
	"color" varchar(7) NOT NULL,
	CONSTRAINT "stack_slug_unique" UNIQUE("slug")
);
--> statement-breakpoint
CREATE TABLE "tx_project" (
	"project_id" uuid NOT NULL,
	"language_code" varchar(10) NOT NULL,
	"slug" varchar(120) NOT NULL,
	"title" varchar(200) NOT NULL,
	"meta_title" varchar(200),
	"meta_description" varchar(500),
	CONSTRAINT "tx_project_project_id_language_code_pk" PRIMARY KEY("project_id","language_code"),
	CONSTRAINT "tx_project_languageCode_slug_unique" UNIQUE("language_code","slug")
);
--> statement-breakpoint
CREATE TABLE "tx_project_bloc" (
	"project_bloc_id" uuid NOT NULL,
	"language_code" varchar(10) NOT NULL,
	"title" varchar(200) NOT NULL,
	"content" text NOT NULL,
	CONSTRAINT "tx_project_bloc_project_bloc_id_language_code_pk" PRIMARY KEY("project_bloc_id","language_code")
);
--> statement-breakpoint
CREATE TABLE "label" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"project_id" uuid NOT NULL,
	"slug" varchar(120) NOT NULL,
	"name" varchar(100) NOT NULL,
	"color" varchar(7) NOT NULL,
	CONSTRAINT "label_projectId_slug_unique" UNIQUE("project_id","slug")
);
--> statement-breakpoint
CREATE TABLE "status" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"slug" varchar(120) NOT NULL,
	"name" varchar(100) NOT NULL,
	"category" "status_category" NOT NULL,
	"position" integer NOT NULL,
	"color" varchar(7) NOT NULL,
	CONSTRAINT "status_slug_unique" UNIQUE("slug")
);
--> statement-breakpoint
CREATE TABLE "ticket" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"name" varchar(300) NOT NULL,
	"body" text,
	"priority" "ticket_priority",
	"position" integer NOT NULL,
	"start_date" timestamp with time zone,
	"end_date" timestamp with time zone,
	"is_archived" boolean DEFAULT false NOT NULL,
	"project_id" uuid NOT NULL,
	"parent_id" uuid,
	"status_id" uuid NOT NULL,
	"created_at" timestamp with time zone DEFAULT now() NOT NULL,
	"updated_at" timestamp with time zone DEFAULT now() NOT NULL
);
--> statement-breakpoint
CREATE TABLE "ticket_attachment" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"ticket_id" uuid NOT NULL,
	"file_name" varchar(255) NOT NULL,
	"mime_type" varchar(255) NOT NULL,
	"size_bytes" integer NOT NULL,
	"storage_key" varchar(1024) NOT NULL,
	"created_at" timestamp with time zone DEFAULT now() NOT NULL,
	CONSTRAINT "ticket_attachment_storageKey_unique" UNIQUE("storage_key")
);
--> statement-breakpoint
CREATE TABLE "ticket_label" (
	"ticket_id" uuid NOT NULL,
	"label_id" uuid NOT NULL,
	CONSTRAINT "ticket_label_ticket_id_label_id_pk" PRIMARY KEY("ticket_id","label_id")
);
--> statement-breakpoint
CREATE TABLE "diagram" (
	"id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
	"title" varchar(200) NOT NULL,
	"type" "diagram_type" NOT NULL,
	"source" "diagram_source" NOT NULL,
	"project_id" uuid,
	"created_at" timestamp with time zone DEFAULT now() NOT NULL,
	"updated_at" timestamp with time zone DEFAULT now() NOT NULL,
	"github_repo" varchar(255),
	"github_path" varchar(1024),
	"github_branch" varchar(255),
	"github_active_pr" integer,
	"raw_content" text,
	"layout_metadata" jsonb,
	CONSTRAINT "diagram_source_fields" CHECK (("diagram"."source" = 'github' AND "diagram"."github_repo" IS NOT NULL AND "diagram"."github_path" IS NOT NULL AND "diagram"."github_branch" IS NOT NULL)
       OR ("diagram"."source" = 'database' AND "diagram"."raw_content" IS NOT NULL))
);
--> statement-breakpoint
ALTER TABLE "project_bloc" ADD CONSTRAINT "project_bloc_project_id_project_id_fk" FOREIGN KEY ("project_id") REFERENCES "public"."project"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "project_stack" ADD CONSTRAINT "project_stack_project_id_project_id_fk" FOREIGN KEY ("project_id") REFERENCES "public"."project"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "project_stack" ADD CONSTRAINT "project_stack_stack_id_stack_id_fk" FOREIGN KEY ("stack_id") REFERENCES "public"."stack"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "tx_project" ADD CONSTRAINT "tx_project_project_id_project_id_fk" FOREIGN KEY ("project_id") REFERENCES "public"."project"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "tx_project" ADD CONSTRAINT "tx_project_language_code_language_code_fk" FOREIGN KEY ("language_code") REFERENCES "public"."language"("code") ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "tx_project_bloc" ADD CONSTRAINT "tx_project_bloc_project_bloc_id_project_bloc_id_fk" FOREIGN KEY ("project_bloc_id") REFERENCES "public"."project_bloc"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "tx_project_bloc" ADD CONSTRAINT "tx_project_bloc_language_code_language_code_fk" FOREIGN KEY ("language_code") REFERENCES "public"."language"("code") ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "label" ADD CONSTRAINT "label_project_id_project_id_fk" FOREIGN KEY ("project_id") REFERENCES "public"."project"("id") ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "ticket" ADD CONSTRAINT "ticket_project_id_project_id_fk" FOREIGN KEY ("project_id") REFERENCES "public"."project"("id") ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "ticket" ADD CONSTRAINT "ticket_parent_id_ticket_id_fk" FOREIGN KEY ("parent_id") REFERENCES "public"."ticket"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "ticket" ADD CONSTRAINT "ticket_status_id_status_id_fk" FOREIGN KEY ("status_id") REFERENCES "public"."status"("id") ON DELETE no action ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "ticket_attachment" ADD CONSTRAINT "ticket_attachment_ticket_id_ticket_id_fk" FOREIGN KEY ("ticket_id") REFERENCES "public"."ticket"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "ticket_label" ADD CONSTRAINT "ticket_label_ticket_id_ticket_id_fk" FOREIGN KEY ("ticket_id") REFERENCES "public"."ticket"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "ticket_label" ADD CONSTRAINT "ticket_label_label_id_label_id_fk" FOREIGN KEY ("label_id") REFERENCES "public"."label"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "diagram" ADD CONSTRAINT "diagram_project_id_project_id_fk" FOREIGN KEY ("project_id") REFERENCES "public"."project"("id") ON DELETE set null ON UPDATE no action;--> statement-breakpoint
CREATE INDEX "status_position_index" ON "status" USING btree ("position");--> statement-breakpoint
CREATE INDEX "ticket_project_id_status_id_index" ON "ticket" USING btree ("project_id","status_id");--> statement-breakpoint
CREATE INDEX "ticket_parent_id_index" ON "ticket" USING btree ("parent_id");